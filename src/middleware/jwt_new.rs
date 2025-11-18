use actix_web::{
    Error, HttpMessage, HttpResponse,
    dev::{Service, ServiceRequest, ServiceResponse, Transform, forward_ready},
};
use futures_util::future::LocalBoxFuture;
use jsonwebtoken::{DecodingKey, Validation, decode};
use serde::{Deserialize, Serialize};
use std::env;
use std::future::{Ready, ready};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub email: String,
    pub sub: String, // user_id as string
    pub iat: usize,  // issued at
    pub exp: usize,  // expiration time
}

#[derive(Debug, Clone)]
pub struct TokenData {
    pub email: String,
    pub user_id: i32,
}

pub struct JwtMiddleware;

impl<S, B> Transform<S, ServiceRequest> for JwtMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = JwtMiddlewareService<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(JwtMiddlewareService { service }))
    }
}

pub struct JwtMiddlewareService<S> {
    service: S,
}

impl<S, B> Service<ServiceRequest> for JwtMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        // Get Authorization header
        let auth_header = req.headers().get("Authorization");

        let token = match auth_header {
            Some(header) => {
                let header_str = match header.to_str() {
                    Ok(s) => s,
                    Err(_) => {
                        return Box::pin(async move {
                            Err(actix_web::error::ErrorUnauthorized(
                                "Invalid authorization header",
                            ))
                        });
                    }
                };

                if header_str.starts_with("Bearer ") {
                    &header_str[7..]
                } else {
                    return Box::pin(async move {
                        Err(actix_web::error::ErrorUnauthorized("Invalid token format"))
                    });
                }
            }
            None => {
                return Box::pin(async move {
                    Err(actix_web::error::ErrorUnauthorized(
                        "Missing authorization header",
                    ))
                });
            }
        };

        // Verify token
        let secret = env::var("JWT_SECRET").unwrap_or_else(|_| "default_secret_key".to_string());

        let token_data = match decode::<Claims>(
            token,
            &DecodingKey::from_secret(secret.as_ref()),
            &Validation::default(),
        ) {
            Ok(data) => data,
            Err(e) => {
                eprintln!("JWT decode error: {:?}", e);
                return Box::pin(async move {
                    Err(actix_web::error::ErrorUnauthorized(
                        "Invalid or expired token",
                    ))
                });
            }
        };

        // Parse user_id
        let user_id = match token_data.claims.sub.parse::<i32>() {
            Ok(id) => id,
            Err(_) => {
                return Box::pin(async move {
                    Err(actix_web::error::ErrorUnauthorized("Invalid token claims"))
                });
            }
        };

        // Store token data in request extensions
        req.extensions_mut().insert(TokenData {
            email: token_data.claims.email.clone(),
            user_id,
        });

        let fut = self.service.call(req);

        Box::pin(async move {
            let res = fut.await?;
            Ok(res)
        })
    }
}
