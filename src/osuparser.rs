use std::env;

// Создание структуры с апи данным для соу
struct Apikeys {
    clientid : u64,
    secretkey : String,
}


// создание структуры для хранение статистики
pub struct Stats {
    pub pp: f32,
    pub country: String,
    pub country_rank: u32,
    pub global_rank: u32,
    pub avatar_url : String,
}

// создание структуры для хранение статистики в любимом режиме
pub struct StatsBestgame {
    pub pp: f32,
    pub country: String,
    pub country_rank: u32,
    pub global_rank: u32,
    pub gamemode: String,
    pub avatar_url: String,
}

pub struct Rank {
    
    pub global_rank : i64,

    pub country_rank : i64,


}

use rosu_v2::{model::user::UserBeatmapsetsKind::Favourite, prelude::*, request};

//функция, импортирующая с .env client_id и api_token
async fn osu_connect() -> Result<Osu, OsuError> {
    // dotenvy::dotenv().expect("Не удалось прочитать файл .env");

    // считываем данные с .env
    let api_clientid_str : String = env::var("CLIENT_ID").expect("переменнная не найдена");
    let api_clientid_num : u64 = api_clientid_str.parse::<u64>().expect("Значение не является валидным для u64");

    let api_secretkey : String = env::var("SECRET_KEY").expect("переменная не найдена");


    // загружаем данные в структуру, чтобы потом их возвращать из функции
    let keysapi = Apikeys {
        clientid : api_clientid_num,
        secretkey : api_secretkey,
    };
   Ok(Osu::new(keysapi.clientid, keysapi.secretkey).await?)

}


//функция для парсинга скоров
pub async fn parsing_scores(username: &str, gamemode: &str) -> Result<Stats, OsuError> {



    // коннектимся к апи в осу
    let osu_connection = osu_connect().await?;




    // считываем гейммод и парсим соответсвующие данные
    let get_user = match gamemode {
        "osu!std" => osu_connection.user(username).mode(GameMode::Osu).await?,

        "osu!mania" => osu_connection.user(username).mode(GameMode::Mania).await?,

        "osu!catch" => osu_connection.user(username).mode(GameMode::Catch).await?,

        "osu!taiko" => osu_connection.user(username).mode(GameMode::Taiko).await?,

        _ => osu_connection.user(username).mode(GameMode::Osu).await?,
    };



    // готовим перменные для записи данных
    let mut user_pp = 0.0;
    let user_country = get_user.country.to_string();
    let mut user_countryrank = 0;
    let mut user_globalrank = 0;
    let user_avatarurl: String = get_user.avatar_url.to_string();



    // записываем статистику
    match get_user.statistics {
        Some(stats) => {
            user_pp = stats.pp;
            // user_country = get_user.country.to_string();
            user_countryrank = stats.country_rank.unwrap_or(0);
            user_globalrank = stats.global_rank.unwrap_or(0);
            // user_avatar_url = get_user.avatar_url.to_string();
        },

        None => {},
    }
    

    // передаем полученные данные в структуру
    let user_stats = Stats {
        pp: user_pp,
        country: user_country,
        country_rank: user_countryrank,
        global_rank: user_globalrank,
        avatar_url : user_avatarurl,
    };
    Ok(user_stats)




}

// функция для парсинга скоров в любимом режиме
pub async fn pars_score_bestgame(username: &str) -> Result<StatsBestgame, OsuError> {


    // запускаем подключение к апи осу
    let osu_connection = osu_connect().await?;


    // парсим данные пользователя
    let get_user = osu_connection.user(username).mode(GameMode::Osu).await?;


    // получаем любимый режим
    let favorite_gamemode = get_user.mode;


    // парсим окончательно данные, с учетом любимого режима(по дефолту на сайте в осу это стд)
    let end_get_user = osu_connection.user(username).mode(favorite_gamemode).await?;


    // готовим переменные
    let mut user_pp = 0.0;
    let user_country = end_get_user.country.to_string();
    let mut user_countryrank = 0;
    let mut user_globalrank = 0;
    let mut user_gamemode = "осу!стандарт";
    let user_avatarurl: String = end_get_user.avatar_url.to_string();



    // записываем данные
    match end_get_user.statistics {
            Some(stats) => {
            user_pp = stats.pp;
            // user_country = end_get_user.country.to_string();
            user_countryrank = stats.country_rank.unwrap_or(0);
            user_globalrank = stats.global_rank.unwrap_or(0);
            user_gamemode = match favorite_gamemode {
                GameMode::Osu => "осу!стандарт",
                GameMode::Mania => "осу!мания",
                GameMode::Taiko => "осу!тайко",
                GameMode::Catch => "осу!катч",
            };

        },
        None => {},



    }
    
    // передаем в структуру
    let user_stats = StatsBestgame {
        pp: user_pp,
        country: user_country,
        country_rank: user_countryrank,
        global_rank: user_globalrank,
        gamemode: user_gamemode.to_string(),
        avatar_url :  user_avatarurl,
    };


    Ok(user_stats)

    

}


// проверяет, существует ли такой пользователь в игре или нет
pub async fn check_user(username: &str) -> Result<bool, OsuError> {
    
    let osu_connection = osu_connect().await?;

    let check_user = osu_connection.user(username).await;

    match check_user {

        Ok(_) => Ok(true),

        Err(_) => Ok(false),

    }
}


// получение ранга в осу
pub async fn get_rank(username: &str) -> Result<Rank, OsuError> {

    let osu = osu_connect().await?;

    let user_extended = osu.user(username).await?;

    let favourite_gamemode = user_extended.mode;

    let request_osu = osu.user(username).mode(favourite_gamemode).await?;

    
    let result= match request_osu.statistics {

        Some(stats) => Rank {
            global_rank : stats.global_rank.unwrap_or(0) as i64,
            country_rank : stats.country_rank.unwrap_or(0) as i64
        },

        None => Rank {
            global_rank : 0,
            country_rank : 0
        }

    };

    Ok(result)



}