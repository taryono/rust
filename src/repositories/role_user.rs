use crate::entities::{RoleUsersEntity, role_users};
use sea_orm::*;

pub struct RoleUserRepository;

impl RoleUserRepository {
    pub async fn find_all(db: &DatabaseConnection) -> Result<Vec<role_users::Model>, DbErr> {
        RoleUsersEntity::find().all(db).await
    }

    pub async fn find_by_user_id(
        db: &DatabaseConnection,
        user_id: i32,
    ) -> Result<Vec<role_users::Model>, DbErr> {
        RoleUsersEntity::find()
            .filter(role_users::Column::UserId.eq(user_id))
            .all(db)
            .await
    }

    pub async fn find_by_role_id(
        db: &DatabaseConnection,
        role_id: i32,
    ) -> Result<Vec<role_users::Model>, DbErr> {
        RoleUsersEntity::find()
            .filter(role_users::Column::RoleId.eq(role_id))
            .all(db)
            .await
    }

    pub async fn exists(
        db: &DatabaseConnection,
        user_id: i32,
        role_id: i32,
    ) -> Result<bool, DbErr> {
        let count = RoleUsersEntity::find()
            .filter(role_users::Column::UserId.eq(user_id))
            .filter(role_users::Column::RoleId.eq(role_id))
            .count(db)
            .await?;

        Ok(count > 0)
    }
}
