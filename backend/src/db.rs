use sqlx::PgPool;
use std::env;

pub async fn connect_db() -> PgPool {
    let db_url = env::var("DATABASE_URL").unwrap();
    PgPool::connect(&db_url).await.unwrap()
}
