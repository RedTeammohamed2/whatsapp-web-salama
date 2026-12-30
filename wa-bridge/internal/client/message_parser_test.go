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

	text, quoted, mediaType := extractTextAndQuote(msg)
	if text != "موافق" || mediaType != "text" {
		t.Fatalf("expected ('موافق', 'text'), got (%q, %q)", text, mediaType)
	}
	if quoted == nil || *quoted != "MSG-SUMMARY-1" {
		t.Fatalf("expected quoted ID MSG-SUMMARY-1, got %v", quoted)
	}
}

func TestExtractTextAndQuote_MediaPlaceholdersAndCaptions(t *testing.T) {
	imgNoCap := &waE2E.Message{ImageMessage: &waE2E.ImageMessage{}}
	if text, _, mt := extractTextAndQuote(imgNoCap); text != "[صورة]" || mt != "image" {
		t.Fatalf("expected image placeholder, got %q (%s)", text, mt)
	}

	audioPTT := &waE2E.Message{AudioMessage: &waE2E.AudioMessage{PTT: proto.Bool(true)}}
	if text, _, mt := extractTextAndQuote(audioPTT); text != "[رسالة صوتية]" || mt != "audio" {
		t.Fatalf("expected voice placeholder, got %q (%s)", text, mt)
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
	if text, _, mt := extractTextAndQuote(docNamed); text != "[ملف: invoice.pdf]" || mt != "document" {
		t.Fatalf("expected named doc placeholder, got %q (%s)", text, mt)
	}
}
