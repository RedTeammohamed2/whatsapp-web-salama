package client

import (
	"context"
	"fmt"
	"strings"
	"sync"
	"time"

	"go.mau.fi/whatsmeow"
	"go.mau.fi/whatsmeow/proto/waE2E"
	"go.mau.fi/whatsmeow/store"
	"go.mau.fi/whatsmeow/store/sqlstore"
	"go.mau.fi/whatsmeow/types"
	"go.mau.fi/whatsmeow/types/events"
	waLog "go.mau.fi/whatsmeow/util/log"
	"google.golang.org/protobuf/proto"
	_ "modernc.org/sqlite"

	"salama-wa/wa-bridge/internal/protocol"
)

type Emitter func(v any)

// Bridge isolates the whatsmeow WhatsApp client behind simple thread-safe methods.
type Bridge struct {
	mu           sync.Mutex
	client       *whatsmeow.Client
	container    *sqlstore.Container
	emit         Emitter
	ctx          context.Context
	syncMu       sync.Mutex
	lastAutoSync time.Time
}

func NewBridge(emit Emitter) *Bridge {
	store.SetOSInfo("Salama WA", [3]uint32{0, 1, 0})
	return &Bridge{
		emit: emit,
		ctx:  context.Background(),
	}
}

func (b *Bridge) Connect(ctx context.Context, sessionDBPath string) error {
	b.mu.Lock()
	defer b.mu.Unlock()

	b.ctx = ctx

	if b.client != nil && b.client.IsConnected() {
		if b.client.Store.ID != nil {
			b.emit(protocol.NewEvent("event:connected", protocol.ConnectedEvent{
				SelfJID:  b.client.Store.ID.String(),
				PushName: b.client.Store.PushName,
			}))
		}
		return nil
	}

	if b.client != nil {
		b.client.Disconnect()
		b.client = nil
	}

	if b.container == nil {
		dsn := fmt.Sprintf("file:%s?_pragma=foreign_keys(1)&_pragma=journal_mode(WAL)&_pragma=busy_timeout(5000)", sessionDBPath)
		container, err := sqlstore.New(ctx, "sqlite", dsn, waLog.Noop)
		if err != nil {
			return fmt.Errorf("open session store: %w", err)
		}
		b.container = container
	}

	deviceStore, err := b.container.GetFirstDevice(ctx)
	if err != nil {
		return fmt.Errorf("get device store: %w", err)
	}

	cli := whatsmeow.NewClient(deviceStore, waLog.Noop)
	cli.AddEventHandler(b.handleEvent)
	b.client = cli

	if cli.Store.ID == nil {
		qrChan, err := cli.GetQRChannel(ctx)
		if err != nil {
			return fmt.Errorf("get qr channel: %w", err)
		}
		if err := cli.Connect(); err != nil {
			return fmt.Errorf("connect for qr: %w", err)
		}
		go b.listenQR(qrChan)
	} else {
		if err := cli.Connect(); err != nil {
			return fmt.Errorf("reconnect: %w", err)
		}
	}
	return nil
}

func (b *Bridge) listenQR(qrChan <-chan whatsmeow.QRChannelItem) {
	for evt := range qrChan {
		switch evt.Event {
		case "code":
			b.emit(protocol.NewEvent("event:qr_code", protocol.QRCodeEvent{
				QRData:       evt.Code,
				ExpiresInSec: int(evt.Timeout.Seconds()),
			}))
		case "timeout", "error":
			b.emit(protocol.NewEvent("event:disconnected", protocol.DisconnectedEvent{
				Reason: evt.Event,
			}))
		}
	}
}

func (b *Bridge) Disconnect() {
	b.mu.Lock()
	defer b.mu.Unlock()
	if b.client != nil {
		b.client.Disconnect()
	}
	b.emit(protocol.NewEvent("event:disconnected", protocol.DisconnectedEvent{Reason: "manual"}))
}

func (b *Bridge) Logout(ctx context.Context) error {
	b.mu.Lock()
	defer b.mu.Unlock()
	if b.client == nil {
		return nil
	}
	err := b.client.Logout(ctx)
	b.client.Disconnect()
	b.client = nil
	b.emit(protocol.NewEvent("event:disconnected", protocol.DisconnectedEvent{Reason: "logout"}))
	return err
}

func (b *Bridge) SendTyping(ctx context.Context, jidStr string, state string) error {
	b.mu.Lock()
	cli := b.client
	b.mu.Unlock()
	if cli == nil || !cli.IsConnected() {
		return fmt.Errorf("whatsapp not connected")
	}
	jid, err := types.ParseJID(jidStr)
	if err != nil {
		return fmt.Errorf("invalid jid: %w", err)
	}
	presence := types.ChatPresencePaused
	if strings.EqualFold(state, "composing") {
		presence = types.ChatPresenceComposing
	}
	return cli.SendChatPresence(ctx, jid, presence, types.ChatPresenceMediaText)
}

func (b *Bridge) SendMessage(ctx context.Context, p protocol.SendMessageParams) (string, error) {
	b.mu.Lock()
	cli := b.client
	b.mu.Unlock()
	if cli == nil || !cli.IsConnected() {
		return "", fmt.Errorf("whatsapp not connected")
	}
	jid, err := types.ParseJID(p.JID)
	if err != nil {
		return "", fmt.Errorf("invalid jid: %w", err)
	}

	msg := &waE2E.Message{}
	if p.QuotedMsgID != nil && *p.QuotedMsgID != "" {
		msg.ExtendedTextMessage = &waE2E.ExtendedTextMessage{
			Text: proto.String(p.Text),
			ContextInfo: &waE2E.ContextInfo{
				StanzaID: p.QuotedMsgID,
			},
		}
	} else {
		msg.Conversation = proto.String(p.Text)
	}

	resp, err := cli.SendMessage(ctx, jid, msg)
	if err != nil {
		return "", fmt.Errorf("send message: %w", err)
	}
	return resp.ID, nil
}

func (b *Bridge) handleEvent(raw any) {
	switch evt := raw.(type) {
	case *events.Connected:
		b.mu.Lock()
		cli := b.client
		ctx := b.ctx
		b.mu.Unlock()
		if cli != nil && cli.Store.ID != nil {
			b.emit(protocol.NewEvent("event:connected", protocol.ConnectedEvent{
				SelfJID:  cli.Store.ID.String(),
				PushName: cli.Store.PushName,
			}))
			go func() {
				_, _ = b.SyncContactsAuto(ctx)
			}()
		}

	case *events.OfflineSyncCompleted:
		b.mu.Lock()
		ctx := b.ctx
		b.mu.Unlock()
		go func() {
			_, _ = b.SyncContactsAuto(ctx)
		}()

	case *events.HistorySync:
		b.mu.Lock()
		ctx := b.ctx
		b.mu.Unlock()
		go b.handleHistorySync(ctx, evt)

	case *events.Disconnected:
		b.emit(protocol.NewEvent("event:disconnected", protocol.DisconnectedEvent{Reason: "network"}))

	case *events.LoggedOut:
		b.emit(protocol.NewEvent("event:disconnected", protocol.DisconnectedEvent{Reason: "logged_out"}))

	case *events.Message:
		text, quotedID := extractTextAndQuote(evt.Message)
		if strings.TrimSpace(text) == "" {
			return
		}

		b.mu.Lock()
		cli := b.client
		ctx := b.ctx
		b.mu.Unlock()

		// For DMs, alt address is RecipientAlt when FromMe else SenderAlt.
		altJID := evt.Info.SenderAlt
		if evt.Info.IsFromMe && !evt.Info.RecipientAlt.IsEmpty() {
			altJID = evt.Info.RecipientAlt
		}

		resolvedJID, ok := b.resolveChatJID(ctx, cli, evt.Info.Chat, altJID)
		if !ok {
			return
		}

		pushFallback := evt.Info.PushName
		if evt.Info.IsFromMe {
			// Don't overwrite the customer's display name with our own push name.
			pushFallback = ""
		}
		displayName := b.resolveDisplayName(ctx, cli, resolvedJID, pushFallback)

		b.emit(protocol.NewEvent("event:incoming_message", protocol.IncomingMessageEvent{
			WaMsgID:     evt.Info.ID,
			SenderJID:   resolvedJID.String(),
			SenderName:  displayName,
			IsGroup:     evt.Info.IsGroup || resolvedJID.Server == types.GroupServer,
			FromMe:      evt.Info.IsFromMe,
			Text:        text,
			QuotedMsgID: quotedID,
			Timestamp:   evt.Info.Timestamp.Unix(),
		}))
	}
}
