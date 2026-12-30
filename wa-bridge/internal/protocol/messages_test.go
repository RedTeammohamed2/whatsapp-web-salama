package protocol

import (
	"encoding/json"
	"testing"
)

func TestUnmarshalRpcRequest(t *testing.T) {
	raw := `{"jsonrpc":"2.0","id":"req-1","method":"send_message","params":{"jid":"201012345678@s.whatsapp.net","text":"أهلاً بك","quoted_msg_id":null}}`
	var req RpcRequest
	if err := json.Unmarshal([]byte(raw), &req); err != nil {
		t.Fatalf("expected valid RpcRequest, got error: %v", err)
	}
	if req.ID != "req-1" || req.Method != "send_message" {
		t.Fatalf("unexpected request fields: %+v", req)
	}
	var params SendMessageParams
	if err := json.Unmarshal(req.Params, &params); err != nil {
		t.Fatalf("expected valid params, got error: %v", err)
	}
	if params.JID != "201012345678@s.whatsapp.net" || params.Text != "أهلاً بك" {
		t.Fatalf("unexpected params: %+v", params)
	}
}

func TestMarshalIncomingMessageEvent(t *testing.T) {
	evt := NewEvent("event:incoming_message", IncomingMessageEvent{
		WaMsgID:    "3EB0ABC",
		SenderJID:  "201012345678@s.whatsapp.net",
		SenderName: "أحمد محمد",
		IsGroup:    false,
		FromMe:     false,
		Text:       "بكام الباقة؟",
		Timestamp:  1798660000,
	})
	data, err := json.Marshal(evt)
	if err != nil {
		t.Fatalf("marshal failed: %v", err)
	}
	var decoded map[string]any
	if err := json.Unmarshal(data, &decoded); err != nil {
		t.Fatalf("unmarshal check failed: %v", err)
	}
	if decoded["jsonrpc"] != "2.0" || decoded["method"] != "event:incoming_message" {
		t.Fatalf("unexpected envelope: %+v", decoded)
	}
}

func TestMarshalRpcErrorResponse(t *testing.T) {
	resp := NewErrorResponse("req-2", -32001, "not connected")
	data, err := json.Marshal(resp)
	if err != nil {
		t.Fatalf("marshal failed: %v", err)
	}
	var decoded RpcResponse
	if err := json.Unmarshal(data, &decoded); err != nil {
		t.Fatalf("unmarshal failed: %v", err)
	}
	if decoded.ID != "req-2" || decoded.Error == nil || decoded.Error.Code != -32001 {
		t.Fatalf("unexpected response: %+v", decoded)
	}
}
