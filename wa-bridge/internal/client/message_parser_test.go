package client

import (
	"testing"

	"go.mau.fi/whatsmeow/proto/waE2E"
	"google.golang.org/protobuf/proto"
)

func TestExtractTextAndQuote_UnwrapsEphemeralAndQuoted(t *testing.T) {
	msg := &waE2E.Message{
		EphemeralMessage: &waE2E.FutureProofMessage{
			Message: &waE2E.Message{
				ExtendedTextMessage: &waE2E.ExtendedTextMessage{
					Text: proto.String("موافق"),
					ContextInfo: &waE2E.ContextInfo{
						StanzaID: proto.String("MSG-SUMMARY-1"),
					},
				},
			},
		},
	}

	text, quoted := extractTextAndQuote(msg)
	if text != "موافق" {
		t.Fatalf("expected 'موافق', got %q", text)
	}
	if quoted == nil || *quoted != "MSG-SUMMARY-1" {
		t.Fatalf("expected quoted ID MSG-SUMMARY-1, got %v", quoted)
	}
}

func TestExtractTextAndQuote_MediaPlaceholdersAndCaptions(t *testing.T) {
	imgNoCap := &waE2E.Message{ImageMessage: &waE2E.ImageMessage{}}
	if text, _ := extractTextAndQuote(imgNoCap); text != "[صورة]" {
		t.Fatalf("expected image placeholder, got %q", text)
	}

	audioPTT := &waE2E.Message{AudioMessage: &waE2E.AudioMessage{PTT: proto.Bool(true)}}
	if text, _ := extractTextAndQuote(audioPTT); text != "[رسالة صوتية]" {
		t.Fatalf("expected voice placeholder, got %q", text)
	}

	docNamed := &waE2E.Message{
		DocumentWithCaptionMessage: &waE2E.FutureProofMessage{
			Message: &waE2E.Message{
				DocumentMessage: &waE2E.DocumentMessage{
					FileName: proto.String("invoice.pdf"),
				},
			},
		},
	}
	if text, _ := extractTextAndQuote(docNamed); text != "[ملف: invoice.pdf]" {
		t.Fatalf("expected named doc placeholder, got %q", text)
	}
}
