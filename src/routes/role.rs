// src/routes/auth.rs
use crate::handlers::role;
use actix_web::web;
use crate::middleware::jwt::JwtMiddleware;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/roles")
            .wrap(JwtMiddleware::new(
                std::env::var("JWT_SECRET").expect("JWT_SECRET must be set"),
            ))
            .route("", web::post().to(role::create_role))
            .route("", web::get().to(role::get_roles))
            .route("/{id}", web::get().to(role::get_role))
            .route("/{id}", web::put().to(role::update_role))
            .route("/{id}", web::delete().to(role::delete_role))
            .route("/{id}/users", web::get().to(role::get_role_users)),
    );
}
