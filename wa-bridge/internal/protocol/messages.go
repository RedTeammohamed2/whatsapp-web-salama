package protocol

import "encoding/json"

// RpcRequest is an incoming command from Rust over stdin (NDJSON).
type RpcRequest struct {
	JSONRPC string          `json:"jsonrpc"`
	ID      string          `json:"id"`
	Method  string          `json:"method"`
	Params  json.RawMessage `json:"params,omitempty"`
}

// RpcError carries a structured JSON-RPC error payload.
type RpcError struct {
	Code    int    `json:"code"`
	Message string `json:"message"`
}

// RpcResponse replies to a matching RpcRequest ID over stdout.
type RpcResponse struct {
	JSONRPC string    `json:"jsonrpc"`
	ID      string    `json:"id"`
	Result  any       `json:"result,omitempty"`
	Error   *RpcError `json:"error,omitempty"`
}

// RpcEvent pushes asynchronous WhatsApp events from Go to Rust over stdout.
type RpcEvent struct {
	JSONRPC string `json:"jsonrpc"`
	Method  string `json:"method"`
	Params  any    `json:"params"`
}

type ConnectParams struct {
	SessionDBPath string `json:"session_db_path"`
}

type SendTypingParams struct {
	JID   string `json:"jid"`
	State string `json:"state"`
}

type SendMessageParams struct {
	JID         string  `json:"jid"`
	Text        string  `json:"text"`
	QuotedMsgID *string `json:"quoted_msg_id,omitempty"`
}

type SendMessageResult struct {
	WaMsgID string `json:"wa_msg_id"`
}

type SyncContactsResult struct {
	SyncedContacts int `json:"synced_contacts"`
}

type QRCodeEvent struct {
	QRData       string `json:"qr_data"`
	ExpiresInSec int    `json:"expires_in_sec"`
}

type ConnectedEvent struct {
	SelfJID  string `json:"self_jid"`
	PushName string `json:"push_name"`
}

type DisconnectedEvent struct {
	Reason string `json:"reason"`
}

type IncomingMessageEvent struct {
	WaMsgID     string  `json:"wa_msg_id"`
	SenderJID   string  `json:"sender_jid"`
	SenderName  string  `json:"sender_name"`
	IsGroup     bool    `json:"is_group"`
	FromMe      bool    `json:"from_me"`
	Text        string  `json:"text"`
	QuotedMsgID *string `json:"quoted_msg_id,omitempty"`
	Timestamp   int64   `json:"timestamp"`
}

type SyncedContact struct {
	JID           string `json:"jid"`
	DisplayName   string `json:"display_name"`
	IsGroup       bool   `json:"is_group"`
	LastMessageAt int64  `json:"last_message_at"`
}

type SyncedMessage struct {
	WaMsgID     string `json:"wa_msg_id"`
	ChatJID     string `json:"chat_jid"`
	DisplayName string `json:"display_name"`
	IsGroup     bool   `json:"is_group"`
	FromMe      bool   `json:"from_me"`
	Text        string `json:"text"`
	Timestamp   int64  `json:"timestamp"`
}

type ContactsSyncEvent struct {
	Contacts      []SyncedContact `json:"contacts"`
	TotalContacts int             `json:"total_contacts"`
	IsFinal       bool            `json:"is_final"`
}

type HistorySyncEvent struct {
	Conversations []SyncedContact `json:"conversations"`
	Messages      []SyncedMessage `json:"messages"`
	IsFinal       bool            `json:"is_final"`
}

type SyncStatusEvent struct {
	State          string `json:"state"`
	SyncedChats    int    `json:"synced_chats"`
	SyncedMessages int    `json:"synced_messages"`
}

type ErrorEvent struct {
	Message string `json:"message"`
}

func NewResultResponse(id string, result any) RpcResponse {
	return RpcResponse{JSONRPC: "2.0", ID: id, Result: result}
}

func NewErrorResponse(id string, code int, msg string) RpcResponse {
	return RpcResponse{JSONRPC: "2.0", ID: id, Error: &RpcError{Code: code, Message: msg}}
}

func NewEvent(method string, params any) RpcEvent {
	return RpcEvent{JSONRPC: "2.0", Method: method, Params: params}
}
