package client

import (
	"context"
	"fmt"
	"strings"
	"sync"
	"time"

	"go.mau.fi/whatsmeow"
	"go.mau.fi/whatsmeow/types"

	"salama-wa/wa-bridge/internal/protocol"
)

// GetContactProfile retrieves avatar URL, about/bio (or group topic), display name,
// and subscribes to live presence updates for the selected contact.
func (b *Bridge) GetContactProfile(ctx context.Context, jidStr string) (protocol.ContactProfileResult, error) {
	b.mu.Lock()
	cli := b.client
	b.mu.Unlock()
	if cli == nil || !cli.IsConnected() {
		return protocol.ContactProfileResult{}, fmt.Errorf("whatsapp not connected")
	}

	jid, err := types.ParseJID(jidStr)
	if err != nil {
		return protocol.ContactProfileResult{}, fmt.Errorf("invalid jid: %w", err)
	}
	jid = jid.ToNonAD()
	isGroup := jid.Server == types.GroupServer

	res := protocol.ContactProfileResult{
		JID:         jid.String(),
		DisplayName: b.resolveDisplayName(ctx, cli, jid),
		IsGroup:     isGroup,
	}

	// Fetch avatar URL (non-fatal if hidden by user privacy settings).
	if pic, err := cli.GetProfilePictureInfo(ctx, jid, &whatsmeow.GetProfilePictureParams{Preview: true}); err == nil && pic != nil {
		res.AvatarURL = strings.TrimSpace(pic.URL)
	}

	if isGroup {
		if gInfo, err := cli.GetGroupInfo(ctx, jid); err == nil && gInfo != nil {
			if name := strings.TrimSpace(gInfo.Name); name != "" {
				res.DisplayName = name
			}
			res.About = strings.TrimSpace(gInfo.Topic)
		}
		return res, nil
	}

	// Fetch Bio/About + VerifiedName for user chats.
	if infoMap, err := cli.GetUserInfo(ctx, []types.JID{jid}); err == nil {
		if uInfo, ok := infoMap[jid]; ok {
			res.About = strings.TrimSpace(uInfo.Status)
			if res.DisplayName == "" && uInfo.VerifiedName != nil && uInfo.VerifiedName.Details != nil {
				res.DisplayName = strings.TrimSpace(uInfo.VerifiedName.Details.GetVerifiedName())
			}
		}
	}

	// Subscribe to real-time online / last-seen presence for this contact.
	_ = cli.SubscribePresence(ctx, jid)

	return res, nil
}

// MarkRead sends a read receipt (blue ticks) back to WhatsApp for incoming message IDs.
func (b *Bridge) MarkRead(ctx context.Context, p protocol.MarkReadParams) error {
	b.mu.Lock()
	cli := b.client
	b.mu.Unlock()
	if cli == nil || !cli.IsConnected() {
		return fmt.Errorf("whatsapp not connected")
	}
	if len(p.MessageIDs) == 0 {
		return nil
	}
	chatJID, err := types.ParseJID(p.JID)
	if err != nil {
		return fmt.Errorf("invalid jid: %w", err)
	}
	chatJID = chatJID.ToNonAD()
	msgIDs := make([]types.MessageID, 0, len(p.MessageIDs))
	for _, id := range p.MessageIDs {
		if trimmed := strings.TrimSpace(id); trimmed != "" {
			msgIDs = append(msgIDs, types.MessageID(trimmed))
		}
	}
	if len(msgIDs) == 0 {
		return nil
	}
	return cli.MarkRead(ctx, msgIDs, time.Now(), chatJID, types.EmptyJID)
}

// RequestChatHistory asks the user's primary WhatsApp phone for older messages
// in a specific chat; the response arrives asynchronously via *events.HistorySync.
func (b *Bridge) RequestChatHistory(ctx context.Context, p protocol.RequestHistoryParams) error {
	b.mu.Lock()
	cli := b.client
	b.mu.Unlock()
	if cli == nil || !cli.IsConnected() {
		return fmt.Errorf("whatsapp not connected")
	}
	chatJID, err := types.ParseJID(p.JID)
	if err != nil {
		return fmt.Errorf("invalid jid: %w", err)
	}
	count := p.Count
	if count <= 0 || count > 100 {
		count = 50
	}
	ts := time.Unix(p.OldestTimestamp, 0)
	if p.OldestTimestamp <= 0 {
		ts = time.Now()
	}

	msgInfo := &types.MessageInfo{
		MessageSource: types.MessageSource{
			Chat:     chatJID.ToNonAD(),
			IsFromMe: p.OldestFromMe,
			IsGroup:  chatJID.Server == types.GroupServer,
		},
		ID:        types.MessageID(p.OldestMsgID),
		Timestamp: ts,
	}

	reqMsg := cli.BuildHistorySyncRequest(msgInfo, count)
	_, err = cli.SendPeerMessage(ctx, reqMsg)
	return err
}

// FetchAvatars concurrently fetches preview profile picture URLs for a small batch
// of visible contacts (max 20 JIDs, 4 concurrent workers) so the chat sidebar displays
// real WhatsApp avatars automatically without risking rate limits.
func (b *Bridge) FetchAvatars(ctx context.Context, jids []string) (map[string]string, error) {
	b.mu.Lock()
	cli := b.client
	b.mu.Unlock()
	if cli == nil || !cli.IsConnected() {
		return map[string]string{}, fmt.Errorf("whatsapp not connected")
	}

	limit := len(jids)
	if limit > 20 {
		limit = 20
	}

	results := make(map[string]string)
	var mu sync.Mutex
	sem := make(chan struct{}, 4)
	var wg sync.WaitGroup

	for _, raw := range jids[:limit] {
		jidStr := strings.TrimSpace(raw)
		if jidStr == "" {
			continue
		}
		jid, err := types.ParseJID(jidStr)
		if err != nil {
			continue
		}
		jid = jid.ToNonAD()

		wg.Add(1)
		go func(target types.JID, key string) {
			defer wg.Done()
			sem <- struct{}{}
			defer func() { <-sem }()

			reqCtx, cancel := context.WithTimeout(ctx, 5*time.Second)
			defer cancel()

			pic, err := cli.GetProfilePictureInfo(reqCtx, target, &whatsmeow.GetProfilePictureParams{Preview: true})
			if err == nil && pic != nil {
				if u := strings.TrimSpace(pic.URL); u != "" {
					mu.Lock()
					results[key] = u
					mu.Unlock()
				}
			}
		}(jid, jidStr)
	}

	wg.Wait()
	return results, nil
}
