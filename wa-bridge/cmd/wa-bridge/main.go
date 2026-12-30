package main

import (
	"bufio"
	"context"
	"encoding/json"
	"os"
	"os/signal"
	"sync"
	"syscall"

	"salama-wa/wa-bridge/internal/client"
	"salama-wa/wa-bridge/internal/protocol"
)

func main() {
	ctx, cancel := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer cancel()

	var writeMu sync.Mutex
	enc := json.NewEncoder(os.Stdout)
	emit := func(v any) {
		writeMu.Lock()
		defer writeMu.Unlock()
		_ = enc.Encode(v)
	}

	bridge := client.NewBridge(emit)

	scanner := bufio.NewScanner(os.Stdin)
	scanner.Buffer(make([]byte, 0, 64*1024), 16*1024*1024)

	for scanner.Scan() {
		line := scanner.Bytes()
		if len(line) == 0 {
			continue
		}

		var req protocol.RpcRequest
		if err := json.Unmarshal(line, &req); err != nil {
			emit(protocol.NewEvent("event:error", protocol.ErrorEvent{Message: "invalid json-rpc request"}))
			continue
		}

		go handleRequest(ctx, bridge, emit, req)
	}

	bridge.Disconnect()
}

func handleRequest(ctx context.Context, bridge *client.Bridge, emit func(any), req protocol.RpcRequest) {
	switch req.Method {
	case "connect":
		var p protocol.ConnectParams
		if err := json.Unmarshal(req.Params, &p); err != nil || p.SessionDBPath == "" {
			emit(protocol.NewErrorResponse(req.ID, -32602, "missing session_db_path"))
			return
		}
		if err := bridge.Connect(ctx, p.SessionDBPath); err != nil {
			emit(protocol.NewErrorResponse(req.ID, -32000, err.Error()))
			return
		}
		emit(protocol.NewResultResponse(req.ID, map[string]bool{"ok": true}))

	case "disconnect":
		bridge.Disconnect()
		emit(protocol.NewResultResponse(req.ID, map[string]bool{"ok": true}))

	case "logout":
		if err := bridge.Logout(ctx); err != nil {
			emit(protocol.NewErrorResponse(req.ID, -32000, err.Error()))
			return
		}
		emit(protocol.NewResultResponse(req.ID, map[string]bool{"ok": true}))

	case "sync_contacts":
		count, err := bridge.SyncContacts(ctx)
		if err != nil {
			emit(protocol.NewErrorResponse(req.ID, -32002, err.Error()))
			return
		}
		emit(protocol.NewResultResponse(req.ID, protocol.SyncContactsResult{SyncedContacts: count}))

	case "get_contact_profile":
		var p protocol.GetProfileParams
		if err := json.Unmarshal(req.Params, &p); err != nil || p.JID == "" {
			emit(protocol.NewErrorResponse(req.ID, -32602, "invalid get_contact_profile params"))
			return
		}
		profile, err := bridge.GetContactProfile(ctx, p.JID)
		if err != nil {
			emit(protocol.NewErrorResponse(req.ID, -32003, err.Error()))
			return
		}
		emit(protocol.NewResultResponse(req.ID, profile))

	case "fetch_avatars":
		var p protocol.FetchAvatarsParams
		if err := json.Unmarshal(req.Params, &p); err != nil {
			emit(protocol.NewErrorResponse(req.ID, -32602, "invalid fetch_avatars params"))
			return
		}
		avatars, err := bridge.FetchAvatars(ctx, p.JIDs)
		if err != nil {
			emit(protocol.NewErrorResponse(req.ID, -32006, err.Error()))
			return
		}
		emit(protocol.NewResultResponse(req.ID, protocol.FetchAvatarsResult{Avatars: avatars}))

	case "mark_read":
		var p protocol.MarkReadParams
		if err := json.Unmarshal(req.Params, &p); err != nil || p.JID == "" {
			emit(protocol.NewErrorResponse(req.ID, -32602, "invalid mark_read params"))
			return
		}
		if err := bridge.MarkRead(ctx, p); err != nil {
			emit(protocol.NewErrorResponse(req.ID, -32004, err.Error()))
			return
		}
		emit(protocol.NewResultResponse(req.ID, map[string]bool{"ok": true}))

	case "request_chat_history":
		var p protocol.RequestHistoryParams
		if err := json.Unmarshal(req.Params, &p); err != nil || p.JID == "" {
			emit(protocol.NewErrorResponse(req.ID, -32602, "invalid request_chat_history params"))
			return
		}
		if err := bridge.RequestChatHistory(ctx, p); err != nil {
			emit(protocol.NewErrorResponse(req.ID, -32005, err.Error()))
			return
		}
		emit(protocol.NewResultResponse(req.ID, map[string]bool{"ok": true}))

	case "send_typing":
		var p protocol.SendTypingParams
		if err := json.Unmarshal(req.Params, &p); err != nil {
			emit(protocol.NewErrorResponse(req.ID, -32602, "invalid send_typing params"))
			return
		}
		if err := bridge.SendTyping(ctx, p.JID, p.State); err != nil {
			emit(protocol.NewErrorResponse(req.ID, -32001, err.Error()))
			return
		}
		emit(protocol.NewResultResponse(req.ID, map[string]bool{"ok": true}))

	case "send_message":
		var p protocol.SendMessageParams
		if err := json.Unmarshal(req.Params, &p); err != nil {
			emit(protocol.NewErrorResponse(req.ID, -32602, "invalid send_message params"))
			return
		}
		waMsgID, err := bridge.SendMessage(ctx, p)
		if err != nil {
			emit(protocol.NewErrorResponse(req.ID, -32001, err.Error()))
			return
		}
		emit(protocol.NewResultResponse(req.ID, protocol.SendMessageResult{WaMsgID: waMsgID}))

	default:
		emit(protocol.NewErrorResponse(req.ID, -32601, "unknown method"))
	}
}
