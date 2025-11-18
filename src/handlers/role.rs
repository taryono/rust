use crate::repositories::RoleRepository;
use actix_web::{HttpResponse, Responder, web};
use sea_orm::DatabaseConnection;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct CreateRoleRequest {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateRoleRequest {
    pub name: Option<String>,
    pub description: Option<String>,
}

pub async fn create_role(
    db: web::Data<DatabaseConnection>,
    body: web::Json<CreateRoleRequest>,
) -> impl Responder {
    match RoleRepository::create(db.get_ref(), body.name.clone(), body.description.clone()).await {
        Ok(role) => HttpResponse::Created().json(role),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Failed to create role: {}", e)
        })),
    }
}

pub async fn get_role(
    db: web::Data<DatabaseConnection>,
    role_id: web::Path<i32>,
) -> impl Responder {
    match RoleRepository::find_by_id(db.get_ref(), *role_id).await {
        Ok(Some(role)) => HttpResponse::Ok().json(role),
        Ok(None) => HttpResponse::NotFound().json(serde_json::json!({
            "error": "Role not found"
        })),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Failed to get role: {}", e)
        })),
    }
}

pub async fn get_roles(db: web::Data<DatabaseConnection>) -> impl Responder {
    match RoleRepository::find_all(db.get_ref()).await {
        Ok(roles) => HttpResponse::Ok().json(roles),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Failed to get roles: {}", e)
        })),
    }
}

pub async fn update_role(
    db: web::Data<DatabaseConnection>,
    role_id: web::Path<i32>,
    body: web::Json<UpdateRoleRequest>,
) -> impl Responder {
    match RoleRepository::update(
        db.get_ref(),
        *role_id,
        body.name.clone(),
        body.description.clone(),
    )
    .await
    {
        Ok(role) => HttpResponse::Ok().json(role),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Failed to update role: {}", e)
        })),
    }
}

pub async fn delete_role(
    db: web::Data<DatabaseConnection>,
    role_id: web::Path<i32>,
) -> impl Responder {
    match RoleRepository::delete(db.get_ref(), *role_id).await {
        Ok(_) => HttpResponse::NoContent().finish(),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Failed to delete role: {}", e)
        })),
    }
}

pub async fn get_role_users(
    db: web::Data<DatabaseConnection>,
    role_id: web::Path<i32>,
) -> impl Responder {
    match RoleRepository::get_role_users(db.get_ref(), *role_id).await {
        Ok(users) => HttpResponse::Ok().json(users),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Failed to get role users: {}", e)
        })),
    }
}
