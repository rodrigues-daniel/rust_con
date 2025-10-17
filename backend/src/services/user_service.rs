use sqlx::PgPool;
use sqlx::Error;
use uuid::Uuid;
use crate::repositories::user_repository::UserRepository;
use crate::dto::user_dto::{CreateUserDto, UpdateUserDto, UserResponseDto};
use crate::errors::app_errors::AppError;

pub struct UserService;

impl UserService {
    pub async fn create_user(pool: &PgPool, dto: CreateUserDto) -> Result<UserResponseDto,AppError> {
        let user = UserRepository::create(pool, dto).await?;
        
        Ok(UserResponseDto {
            id: user.id,
            name: user.name,
            email: user.email,
        })
    }

    pub async fn get_all_users(pool: &PgPool) -> Result<Vec<UserResponseDto>,Error> {
        let users = UserRepository::find_all(pool).await?;
        
        Ok(users.into_iter().map(|u| UserResponseDto {
            id: u.id,
            name: u.name,
            email: u.email,
        }).collect())
    }

    pub async fn get_user_by_id(pool: &PgPool, id: Uuid) -> Result<UserResponseDto,Error> {
        let user = UserRepository::find_by_id(pool, id).await?;
        
        Ok(UserResponseDto {
            id: user.id,
            name: user.name,
            email: user.email,
        })
    }

    pub async fn update_user(pool: &PgPool, id: Uuid, dto: UpdateUserDto) -> Result<UserResponseDto,Error> {
        let user = UserRepository::update(pool, id, dto).await?;
        
        Ok(UserResponseDto {
            id: user.id,
            name: user.name,
            email: user.email,
        })
    }

    pub async fn delete_user(pool: &PgPool, id: Uuid) -> Result<(),Error> {
        UserRepository::delete(pool, id).await
    }
}
