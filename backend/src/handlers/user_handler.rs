use crate::dto::user_dto::{CreateUserDto, UpdateUserDto};
use crate::errors::app_errors::AppError;
use crate::services::user_service::UserService;
use actix_web::{web, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_user(
    pool: web::Data<PgPool>,
    dto: web::Json<CreateUserDto>,
) -> Result <HttpResponse, AppError> {
    let user = UserService::create_user(pool.get_ref(), dto.into_inner()).await?;
    Ok(HttpResponse::Created().json(user))
}

pub async fn get_users(pool: web::Data<PgPool>) -> Result<HttpResponse, AppError> {
    let users = UserService::get_all_users(pool.get_ref()).await?;
    Ok(HttpResponse::Ok().json(users))
}

pub async fn get_user(
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let user = UserService::get_user_by_id(pool.get_ref(), *id).await?;
    Ok(HttpResponse::Ok().json(user))
}

pub async fn update_user(
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
    dto: web::Json<UpdateUserDto>,
) -> Result<HttpResponse, AppError>  {
    let user = UserService::update_user(pool.get_ref(), *id, dto.into_inner()).await?;
    Ok(HttpResponse::Ok().json(user))
}

pub async fn delete_user(
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError>  {
    UserService::delete_user(pool.get_ref(), *id).await?;
    Ok(HttpResponse::NoContent().finish())
}
