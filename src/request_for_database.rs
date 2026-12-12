use rosu_v2::model::user;
use sqlx::sqlite::SqliteQueryResult;
use sqlx::{SqlitePool, query, sqlite::SqliteRow};

use sqlx::Row;

// структура, хранящая подключение к датабазе
pub struct Database {
    pub connect : SqlitePool,
}

#[derive(sqlx::FromRow)]
pub struct ProfileOsu {
    
    pub username : String,

    pub global_rank : i64,

    pub country_rank : i64,

}

// функции для дата базы
impl Database {


    // проверка пользователей в бд
    pub async fn check_user(&self, user_id: i64) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("SELECT user_id FROM users WHERE user_id = ?").bind(user_id)
        .fetch_optional(&self.connect).await?;


        match result {
            Some(_) => Ok(true),

            None => Ok(false),
        }
    }
    
    // добавление пользователей в бд
    pub async fn add_user(&self, user_id: i64) -> Result<(), sqlx::Error> {
        sqlx::query("INSERT INTO users (user_id) VALUES (?)").bind(user_id).execute(&self.connect).await?;
        Ok(())
    }

    // привязкка аккаунта осу к профилю в боте(к бд)
    pub async fn add_username(&self, user_id: i64, nickname: String) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE users SET username_osu = ? WHERE user_id = ?").bind(nickname).bind(user_id).execute(&self.connect).await?;
        Ok(())


    }

    // ставит актив 0 1(нужно для устранения ошибок, связанных с заблокированным чатом)
    pub async fn set_active(&self, user_id: i64) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE users SET active = 0 WHERE user_id = ?").bind(user_id).execute(&self.connect).await?;
        Ok(())
    }
    
    // добавление юзера в таблицу с осу
    pub async fn add_user_osu(&self, data_user: ProfileOsu) -> Result<(), sqlx::Error> {
        sqlx::query("INSERT INTO osu_profile (username, global_rank, country_rank) VALUES (?, ?, ?)  ").bind(data_user.username)
        .bind(data_user.global_rank).bind(data_user.country_rank).execute(&self.connect).await?;

    Ok(())
    }

    // проверяет, есть ли такой пользователь в таблице osu_profile, чтобы не дублировать один и тот же профиль
    pub async fn check_user_osu(&self, username: String) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("SELECT username FROM osu_profile WHERE username = ?")
        .bind(username).fetch_optional(&self.connect).await?;
        
        match result {
            Some(_) => Ok(true),

            None => Ok(false)
        }
    
    }

    // обновляет данные в таблице с осу(чтобы там была актуальная информация для рассылки уведомлений)
    pub async fn update_data(&self, data_user: ProfileOsu) -> Result<(), sqlx::Error> {

        sqlx::query("UPDATE osu_profile SET global_rank = ?, country_rank = ? WHERE username = ? ")
        .bind(data_user.global_rank).bind(data_user.country_rank).bind(data_user.username).execute(&self.connect).await?;
        Ok(())
    }

    // получает всех пользователей в таблице с осу
    pub async fn get_user_osu(&self) -> Result<Vec<ProfileOsu>, sqlx::Error> {
        
        let list_user: Vec<ProfileOsu> = sqlx::query_as("SELECT * FROM osu_profile").fetch_all(&self.connect).await?;

        Ok(list_user)

    }

    // получает юзер айди пользователя из таблицы юзер по никнейму осу, который привязан к профилю
    pub async fn get_user_id(&self, username_osu: String) -> Result<Vec<i64>, sqlx::Error> {
        
        let user_row = sqlx::query("SELECT user_id FROM users WHERE username_osu = ?").bind(username_osu)
        .fetch_all(&self.connect).await?;
        
        let user_id: Vec<i64> = user_row.iter().map(|c| c.get::<i64, _>("user_id")).collect();





        Ok(user_id)
    }

    // удаляет профиль в таблице с осу
    pub async fn delete_osu_profile(&self, username: String) -> Result<(), sqlx::Error> {

        sqlx::query("DELETE FROM osu_profile WHERE username = ?").bind(username).execute(&self.connect).await?;

        Ok(())
    }

    // получает результат об активности пользователя(заблокировал ли он бота или нет)
    pub async fn get_active(&self, user_id: i64) -> Result<i64, sqlx::Error> {
        let active: i64 = sqlx::query_scalar("SELECT active FROM users WHERE user_id = ?").bind(user_id).fetch_one(&self.connect).await?;
        Ok(active)
    }
}