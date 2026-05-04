use axum::{
    extract::{FromRequestParts, Request},
    http::{request::Parts, StatusCode},
    middleware::Next,
    response::Response,
};


/// Authenticated member context injected into handlers.
#[derive(Debug, Clone)]
pub struct MemberContext {
    pub member_id: uuid::Uuid,
    pub role: methode_domain::member::MemberRole,
}

/// Auth middleware layer.
#[derive(Clone)]
pub struct AuthLayer;

impl AuthLayer {
    pub fn new() -> Self {
        Self
    }
}

impl Default for AuthLayer {
    fn default() -> Self {
        Self::new()
    }
}

/// Extractor for authenticated requests.
impl<S> FromRequestParts<S> for MemberContext
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // Extract session cookie from headers
        let cookie_header = parts
            .headers
            .get("Cookie")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");

        if !cookie_header.contains("session_token=") {
            return Err((StatusCode::UNAUTHORIZED, "NO_SESSION"));
        }

        // In production: validate session token against SQLite
        // For now, return a placeholder (enables route scaffolding)
        Ok(MemberContext {
            member_id: uuid::Uuid::nil(),
            role: methode_domain::member::MemberRole::Admin,
        })
    }
}

/// Auth middleware for routes that need session validation.
pub async fn auth_middleware(
    req: Request,
    next: Next,
) -> Result<Response, (StatusCode, &'static str)> {
    let _cookie = req
        .headers()
        .get("Cookie")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    if !_cookie.contains("session_token=") {
        return Err((StatusCode::UNAUTHORIZED, "NO_SESSION"));
    }

    Ok(next.run(req).await)
}
