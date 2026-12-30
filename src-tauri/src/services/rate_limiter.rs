use governor::{Quota, RateLimiter};
use rand::Rng;
use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::Duration;

type DirectLimiter = RateLimiter<
    governor::state::direct::NotKeyed,
    governor::state::InMemoryState,
    governor::clock::DefaultClock,
>;

/// Anti-ban token bucket enforcing safe WhatsApp outbound pacing and human-like typing jitter.
#[derive(Clone)]
pub struct OutboundRateLimiter {
    limiter: Arc<DirectLimiter>,
}

impl OutboundRateLimiter {
    pub fn new(messages_per_minute: u32) -> Self {
        let cap = NonZeroU32::new(messages_per_minute.max(1)).unwrap();
        let quota = Quota::per_minute(cap);
        Self {
            limiter: Arc::new(RateLimiter::direct(quota)),
        }
    }

    pub async fn acquire_slot(&self) {
        self.limiter.until_ready().await;
    }

    /// Computes a randomized typing delay (1.4s–3.2s) proportional to natural human pacing.
    pub fn random_typing_delay() -> Duration {
        let ms = rand::thread_rng().gen_range(1400..=3200);
        Duration::from_millis(ms)
    }
}

impl Default for OutboundRateLimiter {
    fn default() -> Self {
        Self::new(15)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_rate_limiter_allows_initial_slot_and_delay_bounds() {
        let limiter = OutboundRateLimiter::new(60);
        limiter.acquire_slot().await;
        let delay = OutboundRateLimiter::random_typing_delay();
        assert!(delay >= Duration::from_millis(1400));
        assert!(delay <= Duration::from_millis(3200));
    }
}
