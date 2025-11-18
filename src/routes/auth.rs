// src/routes/auth.rs
use crate::handlers::auth;
use crate::middleware::jwt::JwtMiddleware;
use actix_web::web;

// Ubah function signature untuk menerima jwt_secret sebagai parameter
pub fn config(jwt_secret: String) -> impl Fn(&mut web::ServiceConfig) {
    move |cfg: &mut web::ServiceConfig| {
        cfg.service(
            web::scope("/auth")
                // ✅ Public routes (tanpa autentikasi)
                .service(
                    web::scope("")
                        .route("/register", web::post().to(auth::register))
                        .route("/login", web::post().to(auth::login))
                        .route("/refresh", web::post().to(auth::refresh_token))
                        .route("/verify/{token}", web::get().to(auth::verify_email)),
                )
                // ✅ Protected routes (dengan autentikasi)
                .service(
                    web::scope("")
                        .wrap(JwtMiddleware::new(jwt_secret.clone()))
                        .route("/me", web::get().to(auth::me))
                        .route("/logout", web::post().to(auth::logout)),
                ),
        );
    }
}
