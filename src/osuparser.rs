use std::env;

struct Apikeys {
    clientid : u64,
    secretkey : String,
}

pub struct Stats {
    pub pp: f32,
    pub country: String,
    pub country_rank: u32,
    pub global_rank: u32,
}

pub struct StatsBestgame {
    pub pp: f32,
    pub country: String,
    pub country_rank: u32,
    pub global_rank: u32,
    pub gamemode: String,
}

use rosu_v2::prelude::*;

async fn osu_connect() -> Result<Osu, OsuError> {
    // dotenvy::dotenv().expect("Не удалось прочитать файл .env");

    let api_clientid_str : String = env::var("CLIENT_ID").expect("переменнная не найдена");
    let api_clientid_num : u64 = api_clientid_str.parse::<u64>().expect("Значение не является валидным для u64");

    let api_secretkey : String = env::var("SECRET_KEY").expect("переменная не найдена");

    let keysapi = Apikeys {
        clientid : api_clientid_num,
        secretkey : api_secretkey,
    };
   Ok(Osu::new(keysapi.clientid, keysapi.secretkey).await?)

}


pub async fn parsing_scores(username: &str, gamemode: &str) -> Result<Stats, OsuError> {

    let osu_connection = osu_connect().await?;



    let get_user = match gamemode {
        "osu!std" => osu_connection.user(username).mode(GameMode::Osu).await?,

        "osu!mania" => osu_connection.user(username).mode(GameMode::Mania).await?,

        "osu!catch" => osu_connection.user(username).mode(GameMode::Catch).await?,

        "osu!taiko" => osu_connection.user(username).mode(GameMode::Taiko).await?,

        _ => osu_connection.user(username).mode(GameMode::Osu).await?,
    };

    let mut user_pp = 0.0;
    let mut user_country = get_user.country.to_string();
    let mut user_countryrank = 0;
    let mut user_globalrank = 0;



    match get_user.statistics {
        Some(stats) => {
            user_pp = stats.pp;
            user_country = get_user.country.to_string();
            user_countryrank = stats.country_rank.unwrap_or(0);
            user_globalrank = stats.global_rank.unwrap_or(0);
        },

        None => {},
    }
    
    let user_stats = Stats {
        pp: user_pp,
        country: user_country,
        country_rank: user_countryrank,
        global_rank: user_globalrank,
    };
    Ok(user_stats)




}

pub async fn pars_score_bestgame(username: &str) -> Result<StatsBestgame, OsuError> {

    let osu_connection = osu_connect().await?;

    let get_user = osu_connection.user(username).mode(GameMode::Osu).await?;

    let favorite_gamemode = get_user.mode;

    let end_get_user = osu_connection.user(username).mode(favorite_gamemode).await?;

    let mut user_pp = 0.0;
    let mut user_country = end_get_user.country.to_string();
    let mut user_countryrank = 0;
    let mut user_globalrank = 0;
    let mut user_gamemode = "осу!стандарт";

    match end_get_user.statistics {
            Some(stats) => {
            user_pp = stats.pp;
            user_country = end_get_user.country.to_string();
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
    
    let user_stats = StatsBestgame {
        pp: user_pp,
        country: user_country,
        country_rank: user_countryrank,
        global_rank: user_globalrank,
        gamemode: user_gamemode.to_string(),
    };


    Ok(user_stats)

    

}