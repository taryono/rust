use crate::handlers::user;
use crate::middleware::jwt::JwtMiddleware;
use actix_web::web;
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/users")
            .wrap(JwtMiddleware::new(
                std::env::var("JWT_SECRET").expect("JWT_SECRET must be set"),
            ))
            .route("", web::post().to(user::create_user))
            .route("", web::get().to(user::get_users))
            .route("/{id}", web::get().to(user::get_user))
            .route("/{id}", web::put().to(user::update_user))
            .route("/{id}", web::delete().to(user::delete_user))
            .route("/{id}/roles", web::get().to(user::get_user_roles))
            .route("/{id}/roles", web::post().to(user::assign_role_to_user))
            .route(
                "/{user_id}/roles/{role_id}",
                web::delete().to(user::remove_role_from_user),
            ),
    );
}
