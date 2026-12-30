package client

import (
	"context"
	"strings"
	"time"

	"go.mau.fi/whatsmeow"
	"go.mau.fi/whatsmeow/proto/waWeb"
	"go.mau.fi/whatsmeow/types"
	"go.mau.fi/whatsmeow/types/events"

	"salama-wa/wa-bridge/internal/protocol"
)

const (
	contactsSyncBatchSize = 150
	historyMsgBatchSize   = 200
)

// isIgnoredJID filters out broadcast lists, status updates, and newsletters.
func isIgnoredJID(jid types.JID) bool {
	if jid.IsEmpty() {
		return true
	}
	switch jid.Server {
	case types.BroadcastServer, types.NewsletterServer, types.BotServer:
		return true
	}
	return jid.String() == "status@broadcast"
}

// resolveChatJID converts @lid JIDs into canonical @s.whatsapp.net phone JIDs when available.
func (b *Bridge) resolveChatJID(ctx context.Context, cli *whatsmeow.Client, chatJID types.JID, altJID types.JID) (types.JID, bool) {
	if isIgnoredJID(chatJID) {
		return types.EmptyJID, false
	}

	if chatJID.Server == types.GroupServer {
		return chatJID.ToNonAD(), true
	}

	if chatJID.Server == types.HiddenUserServer || chatJID.Server == types.HostedLIDServer {
		if !altJID.IsEmpty() && (altJID.Server == types.DefaultUserServer || altJID.Server == types.LegacyUserServer) {
			return types.NewJID(altJID.User, types.DefaultUserServer), true
		}
		if cli != nil && cli.Store != nil && cli.Store.LIDs != nil {
			if pn, err := cli.Store.LIDs.GetPNForLID(ctx, chatJID.ToNonAD()); err == nil && !pn.IsEmpty() {
				return types.NewJID(pn.User, types.DefaultUserServer), true
			}
		}
		return chatJID.ToNonAD(), true
	}

	if chatJID.Server == types.LegacyUserServer {
		return types.NewJID(chatJID.User, types.DefaultUserServer), true
	}

	return chatJID.ToNonAD(), true
}

func pickContactName(info types.ContactInfo) string {
	for _, candidate := range []string{info.FullName, info.FirstName, info.BusinessName, info.PushName} {
		if trimmed := strings.TrimSpace(candidate); trimmed != "" {
			return trimmed
		}
	}
	return ""
}

// resolveDisplayName returns the best human-readable name from the local contact store or fallbacks.
func (b *Bridge) resolveDisplayName(ctx context.Context, cli *whatsmeow.Client, jid types.JID, fallbacks ...string) string {
	if cli != nil && cli.Store != nil && cli.Store.Contacts != nil && !jid.IsEmpty() {
		if info, err := cli.Store.Contacts.GetContact(ctx, jid.ToNonAD()); err == nil && info.Found {
			if name := pickContactName(info); name != "" {
				return name
			}
		}
	}
	for _, f := range fallbacks {
		if trimmed := strings.TrimSpace(f); trimmed != "" {
			return trimmed
		}
	}
	return ""
}

func webMsgReceiptStatus(webMsg *waWeb.WebMessageInfo) string {
	if webMsg == nil {
		return "SENT"
	}
	switch webMsg.GetStatus() {
	case waWeb.WebMessageInfo_READ:
		return "READ"
	case waWeb.WebMessageInfo_PLAYED:
		return "PLAYED"
	case waWeb.WebMessageInfo_DELIVERY_ACK:
		return "DELIVERED"
	default:
		return "SENT"
	}
}

// SyncContactsAuto throttles back-to-back automatic sync triggers
// (e.g. Connected immediately followed by OfflineSyncCompleted).
func (b *Bridge) SyncContactsAuto(ctx context.Context) (int, error) {
	b.syncMu.Lock()
	if time.Since(b.lastAutoSync) < 15*time.Second {
		b.syncMu.Unlock()
		return 0, nil
	}
	b.lastAutoSync = time.Now()
	b.syncMu.Unlock()
	return b.SyncContacts(ctx)
}

// SyncContacts reads all known WhatsApp contacts (resolving LIDs -> phone numbers)
// and joined groups from whatsmeow's local store and emits batched events to Rust.
func (b *Bridge) SyncContacts(ctx context.Context) (int, error) {
	b.mu.Lock()
	cli := b.client
	b.mu.Unlock()
	if cli == nil || cli.Store == nil {
		return 0, nil
	}

	b.emit(protocol.NewEvent("event:sync_status", protocol.SyncStatusEvent{
		State: "syncing",
	}))

	dedup := make(map[string]protocol.SyncedContact)

	if cli.Store.Contacts != nil {
		allContacts, err := cli.Store.Contacts.GetAllContacts(ctx)
		if err == nil {
			for rawJID, info := range allContacts {
				resolved, ok := b.resolveChatJID(ctx, cli, rawJID, types.EmptyJID)
				if !ok {
					continue
				}
				name := pickContactName(info)
				if resolved.Server == types.HiddenUserServer && name == "" {
					continue
				}
				jidStr := resolved.String()
				existing, exists := dedup[jidStr]
				if !exists || (existing.DisplayName == "" && name != "") {
					dedup[jidStr] = protocol.SyncedContact{
						JID:           jidStr,
						DisplayName:   name,
						IsGroup:       resolved.Server == types.GroupServer,
						LastMessageAt: 0,
					}
				}
			}
		}
	}

	// Fetch joined groups so group names and descriptions (Topic) are available.
	if cli.IsConnected() {
		if groups, err := cli.GetJoinedGroups(ctx); err == nil {
			for _, g := range groups {
				if g == nil || g.JID.IsEmpty() {
					continue
				}
				jidStr := g.JID.ToNonAD().String()
				dedup[jidStr] = protocol.SyncedContact{
					JID:           jidStr,
					DisplayName:   strings.TrimSpace(g.Name),
					About:         strings.TrimSpace(g.Topic),
					IsGroup:       true,
					LastMessageAt: 0,
				}
			}
		}
	}

	all := make([]protocol.SyncedContact, 0, len(dedup))
	for _, c := range dedup {
		all = append(all, c)
	}

	if len(all) == 0 {
		b.emit(protocol.NewEvent("event:sync_status", protocol.SyncStatusEvent{
			State:       "synced",
			SyncedChats: 0,
		}))
		return 0, nil
	}

	for i := 0; i < len(all); i += contactsSyncBatchSize {
		end := i + contactsSyncBatchSize
		if end > len(all) {
			end = len(all)
		}
		b.emit(protocol.NewEvent("event:contacts_sync", protocol.ContactsSyncEvent{
			Contacts:      all[i:end],
			TotalContacts: len(all),
			IsFinal:       end == len(all),
		}))
	}

	b.emit(protocol.NewEvent("event:sync_status", protocol.SyncStatusEvent{
		State:       "synced",
		SyncedChats: len(all),
	}))
	return len(all), nil
}

// handleHistorySync ingests WhatsApp multi-device HistorySync blobs (recent & older chats + messages)
// and streams them in clean batches to Rust for fast transactional SQLite persistence.
func (b *Bridge) handleHistorySync(ctx context.Context, evt *events.HistorySync) {
	if evt == nil || evt.Data == nil {
		return
	}

	b.mu.Lock()
	cli := b.client
	b.mu.Unlock()

	pushNames := make(map[string]string)
	for _, pn := range evt.Data.GetPushnames() {
		if id := strings.TrimSpace(pn.GetID()); id != "" {
			if name := strings.TrimSpace(pn.GetPushname()); name != "" {
				pushNames[id] = name
			}
		}
	}

	convs := evt.Data.GetConversations()
	if len(convs) == 0 {
		return
	}

	b.emit(protocol.NewEvent("event:sync_status", protocol.SyncStatusEvent{
		State: "syncing",
	}))

	syncedConvs := make([]protocol.SyncedContact, 0, len(convs))
	syncedMsgs := make([]protocol.SyncedMessage, 0, 256)
	totalMsgs := 0

	for _, conv := range convs {
		if conv == nil {
			continue
		}

		rawID := strings.TrimSpace(conv.GetID())
		if rawID == "" {
			continue
		}
		chatJID, err := types.ParseJID(rawID)
		if err != nil {
			continue
		}

		var altJID types.JID
		if pnStr := strings.TrimSpace(conv.GetPnJID()); pnStr != "" {
			if parsed, err := types.ParseJID(pnStr); err == nil {
				altJID = parsed
			}
		}

		resolved, ok := b.resolveChatJID(ctx, cli, chatJID, altJID)
		if !ok {
			continue
		}

		isGroup := resolved.Server == types.GroupServer
		jidStr := resolved.String()
		convName := b.resolveDisplayName(ctx, cli, resolved, conv.GetName(), pushNames[jidStr], pushNames[rawID])

		lastTS := int64(conv.GetLastMsgTimestamp())
		if lastTS == 0 {
			lastTS = int64(conv.GetConversationTimestamp())
		}

		for _, histMsg := range conv.GetMessages() {
			if histMsg == nil || histMsg.GetMessage() == nil {
				continue
			}
			webMsg := histMsg.GetMessage()
			key := webMsg.GetKey()
			if key == nil || strings.TrimSpace(key.GetID()) == "" {
				continue
			}

			text, quotedID, mediaType := extractTextAndQuote(webMsg.GetMessage())
			if strings.TrimSpace(text) == "" {
				continue
			}

			ts := int64(webMsg.GetMessageTimestamp())
			if ts > lastTS {
				lastTS = ts
			}

			msgDisplayName := convName
			if msgDisplayName == "" && !key.GetFromMe() {
				msgDisplayName = strings.TrimSpace(webMsg.GetPushName())
				if msgDisplayName != "" {
					convName = msgDisplayName
				}
			}

			syncedMsgs = append(syncedMsgs, protocol.SyncedMessage{
				WaMsgID:       key.GetID(),
				ChatJID:       jidStr,
				DisplayName:   msgDisplayName,
				IsGroup:       isGroup,
				FromMe:        key.GetFromMe(),
				Text:          text,
				MediaType:     mediaType,
				QuotedMsgID:   quotedID,
				ReceiptStatus: webMsgReceiptStatus(webMsg),
				Timestamp:     ts,
			})
			totalMsgs++

			if len(syncedMsgs) >= historyMsgBatchSize {
				b.emit(protocol.NewEvent("event:history_sync", protocol.HistorySyncEvent{
					Conversations: syncedConvs,
					Messages:      syncedMsgs,
					IsFinal:       false,
				}))
				syncedConvs = syncedConvs[:0]
				syncedMsgs = syncedMsgs[:0]
			}
		}

		syncedConvs = append(syncedConvs, protocol.SyncedContact{
			JID:           jidStr,
			DisplayName:   convName,
			IsGroup:       isGroup,
			UnreadCount:   int(conv.GetUnreadCount()),
			LastMessageAt: lastTS,
		})
	}

	b.emit(protocol.NewEvent("event:history_sync", protocol.HistorySyncEvent{
		Conversations: syncedConvs,
		Messages:      syncedMsgs,
		IsFinal:       true,
	}))

	b.emit(protocol.NewEvent("event:sync_status", protocol.SyncStatusEvent{
		State:          "synced",
		SyncedChats:    len(convs),
		SyncedMessages: totalMsgs,
	}))
}
