use crate::entities::{RolesEntity, UsersEntity, roles, users};
use sea_orm::*;

pub struct RoleRepository;

impl RoleRepository {
    pub async fn create(
        db: &DatabaseConnection,
        name: String,
        description: Option<String>,
    ) -> Result<roles::Model, DbErr> {
        let now = chrono::Utc::now().into();

        let role = roles::ActiveModel {
            name: Set(name),
            description: Set(description),
            created_at: Set(now),
            updated_at: Set(now),
            ..Default::default()
        };

        role.insert(db).await
    }

    pub async fn find_by_id(
        db: &DatabaseConnection,
        id: i32,
    ) -> Result<Option<roles::Model>, DbErr> {
        RolesEntity::find_by_id(id).one(db).await
    }

    pub async fn find_by_name(
        db: &DatabaseConnection,
        name: &str,
    ) -> Result<Option<roles::Model>, DbErr> {
        RolesEntity::find()
            .filter(roles::Column::Name.eq(name))
            .one(db)
            .await
    }

    pub async fn find_all(db: &DatabaseConnection) -> Result<Vec<roles::Model>, DbErr> {
        RolesEntity::find().all(db).await
    }

    pub async fn update(
        db: &DatabaseConnection,
        id: i32,
        name: Option<String>,
        description: Option<String>,
    ) -> Result<roles::Model, DbErr> {
        let role = RolesEntity::find_by_id(id)
            .one(db)
            .await?
            .ok_or(DbErr::RecordNotFound("Role not found".to_string()))?;

        let mut role: roles::ActiveModel = role.into();

        if let Some(name) = name {
            role.name = Set(name);
        }
        if let Some(description) = description {
            role.description = Set(Some(description));
        }
        role.updated_at = Set(chrono::Utc::now().into());

        role.update(db).await
    }

    pub async fn delete(db: &DatabaseConnection, id: i32) -> Result<DeleteResult, DbErr> {
        RolesEntity::delete_by_id(id).exec(db).await
    }

    pub async fn get_role_users(
        db: &DatabaseConnection,
        role_id: i32,
    ) -> Result<Vec<users::Model>, DbErr> {
        let role = RolesEntity::find_by_id(role_id)
            .one(db)
            .await?
            .ok_or(DbErr::RecordNotFound("Role not found".to_string()))?;

        role.find_related(UsersEntity).all(db).await
    }
}
