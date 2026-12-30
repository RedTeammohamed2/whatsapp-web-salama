package client

import (
	"fmt"
	"strings"

	"go.mau.fi/whatsmeow/proto/waE2E"
)

// extractTextAndQuote recursively unwraps WhatsApp container messages
// (ephemeral/disappearing, view-once, edited, document-with-caption) and returns
// readable text, any quoted message StanzaID, and normalized media type.
func extractTextAndQuote(msg *waE2E.Message) (string, *string, string) {
	return extractTextAndQuoteDepth(msg, 0)
}

func extractTextAndQuoteDepth(msg *waE2E.Message, depth int) (string, *string, string) {
	if msg == nil || depth > 5 {
		return "", nil, "text"
	}

	// Unwrap WhatsApp wrapper containers (common in disappearing chats & edited messages).
	if eph := msg.GetEphemeralMessage(); eph != nil && eph.GetMessage() != nil {
		return extractTextAndQuoteDepth(eph.GetMessage(), depth+1)
	}
	if vo := msg.GetViewOnceMessage(); vo != nil && vo.GetMessage() != nil {
		return extractTextAndQuoteDepth(vo.GetMessage(), depth+1)
	}
	if vo2 := msg.GetViewOnceMessageV2(); vo2 != nil && vo2.GetMessage() != nil {
		return extractTextAndQuoteDepth(vo2.GetMessage(), depth+1)
	}
	if vo2e := msg.GetViewOnceMessageV2Extension(); vo2e != nil && vo2e.GetMessage() != nil {
		return extractTextAndQuoteDepth(vo2e.GetMessage(), depth+1)
	}
	if dwc := msg.GetDocumentWithCaptionMessage(); dwc != nil && dwc.GetMessage() != nil {
		return extractTextAndQuoteDepth(dwc.GetMessage(), depth+1)
	}
	if ed := msg.GetEditedMessage(); ed != nil && ed.GetMessage() != nil {
		return extractTextAndQuoteDepth(ed.GetMessage(), depth+1)
	}
	if pm := msg.GetProtocolMessage(); pm != nil && pm.GetEditedMessage() != nil {
		return extractTextAndQuoteDepth(pm.GetEditedMessage(), depth+1)
	}

	if conv := strings.TrimSpace(msg.GetConversation()); conv != "" {
		return conv, nil, "text"
	}

	if ext := msg.GetExtendedTextMessage(); ext != nil {
		quoted := extractQuotedID(ext.GetContextInfo())
		if txt := strings.TrimSpace(ext.GetText()); txt != "" {
			return txt, quoted, "text"
		}
	}

	if img := msg.GetImageMessage(); img != nil {
		quoted := extractQuotedID(img.GetContextInfo())
		if cap := strings.TrimSpace(img.GetCaption()); cap != "" {
			return cap, quoted, "image"
		}
		return "[صورة]", quoted, "image"
	}

	if vid := msg.GetVideoMessage(); vid != nil {
		quoted := extractQuotedID(vid.GetContextInfo())
		if cap := strings.TrimSpace(vid.GetCaption()); cap != "" {
			return cap, quoted, "video"
		}
		return "[فيديو]", quoted, "video"
	}

	if doc := msg.GetDocumentMessage(); doc != nil {
		quoted := extractQuotedID(doc.GetContextInfo())
		if cap := strings.TrimSpace(doc.GetCaption()); cap != "" {
			return cap, quoted, "document"
		}
		if name := strings.TrimSpace(doc.GetFileName()); name != "" {
			return fmt.Sprintf("[ملف: %s]", name), quoted, "document"
		}
		return "[ملف]", quoted, "document"
	}

	if aud := msg.GetAudioMessage(); aud != nil {
		quoted := extractQuotedID(aud.GetContextInfo())
		if aud.GetPTT() {
			return "[رسالة صوتية]", quoted, "audio"
		}
		return "[ملف صوتي]", quoted, "audio"
	}

	if st := msg.GetStickerMessage(); st != nil {
		return "[ملصق]", extractQuotedID(st.GetContextInfo()), "sticker"
	}

	if loc := msg.GetLocationMessage(); loc != nil {
		if name := strings.TrimSpace(loc.GetName()); name != "" {
			return fmt.Sprintf("[موقع: %s]", name), extractQuotedID(loc.GetContextInfo()), "location"
		}
		return "[موقع جغرافي]", extractQuotedID(loc.GetContextInfo()), "location"
	}

	if contact := msg.GetContactMessage(); contact != nil {
		if name := strings.TrimSpace(contact.GetDisplayName()); name != "" {
			return fmt.Sprintf("[جهة اتصال: %s]", name), extractQuotedID(contact.GetContextInfo()), "contact"
		}
		return "[جهة اتصال]", extractQuotedID(contact.GetContextInfo()), "contact"
	}

	return "", nil, "text"
}

func extractQuotedID(ctx *waE2E.ContextInfo) *string {
	if ctx == nil {
		return nil
	}
	id := strings.TrimSpace(ctx.GetStanzaID())
	if id == "" {
		return nil
	}
	return &id
}
