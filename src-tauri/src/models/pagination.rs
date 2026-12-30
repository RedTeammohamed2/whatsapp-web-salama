use serde::{Deserialize, Serialize};

pub const DEFAULT_PAGE_SIZE: u32 = 10;
pub const MAX_PAGE_SIZE: u32 = 100;

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageRequest {
    #[serde(default = "default_page")]
    pub page: u32,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

fn default_page() -> u32 {
    1
}

fn default_page_size() -> u32 {
    DEFAULT_PAGE_SIZE
}

impl Default for PageRequest {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: DEFAULT_PAGE_SIZE,
        }
    }
}

impl PageRequest {
    /// Clamps pagination inputs to safe boundaries to prevent full-table scans.
    pub fn validated(self) -> Self {
        let page = self.page.max(1);
        let page_size = if self.page_size == 0 {
            DEFAULT_PAGE_SIZE
        } else {
            self.page_size.min(MAX_PAGE_SIZE)
        };
        Self { page, page_size }
    }

    pub fn offset(self) -> i64 {
        let v = self.validated();
        ((v.page - 1) as i64) * (v.page_size as i64)
    }

    pub fn limit(self) -> i64 {
        self.validated().page_size as i64
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaginatedResponse<T> {
    pub items: Vec<T>,
    pub page: u32,
    pub page_size: u32,
    pub total_items: i64,
    pub total_pages: u32,
}

impl<T> PaginatedResponse<T> {
    pub fn new(items: Vec<T>, req: PageRequest, total_items: i64) -> Self {
        let v = req.validated();
        let total_pages = if total_items <= 0 {
            1
        } else {
            ((total_items as f64) / (v.page_size as f64)).ceil() as u32
        };
        Self {
            items,
            page: v.page,
            page_size: v.page_size,
            total_items,
            total_pages,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_page_request_clamps_bounds() {
        let clamped = PageRequest {
            page: 0,
            page_size: 500,
        }
        .validated();
        assert_eq!(clamped.page, 1);
        assert_eq!(clamped.page_size, MAX_PAGE_SIZE);
        assert_eq!(clamped.offset(), 0);

        let zero_size = PageRequest {
            page: 3,
            page_size: 0,
        }
        .validated();
        assert_eq!(zero_size.page, 3);
        assert_eq!(zero_size.page_size, DEFAULT_PAGE_SIZE);
        assert_eq!(zero_size.offset(), 20);
    }

    #[test]
    fn test_paginated_response_computes_total_pages() {
        let resp = PaginatedResponse::new(vec![1, 2, 3], PageRequest { page: 1, page_size: 5 }, 12);
        assert_eq!(resp.total_pages, 3);
        assert_eq!(resp.total_items, 12);

        let empty = PaginatedResponse::<i32>::new(vec![], PageRequest::default(), 0);
        assert_eq!(empty.total_pages, 1);
    }
}
