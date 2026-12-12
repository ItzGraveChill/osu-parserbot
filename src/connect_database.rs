use std::env;

use sqlx::SqlitePool;

use crate::request_for_database::Database;


pub async fn connect_db() -> Result<Database, sqlx::Error> {

    let path : String = env::var("DATABASE_PATH").expect("Переменная не найдена");
    
    let connect = sqlx::SqlitePool::connect(&path).await?;

    Ok(Database { connect })



}

