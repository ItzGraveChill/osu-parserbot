mod osuparser;

mod request_for_database;

mod connect_database;

use image::load_from_memory;
use osuparser::{parsing_scores, pars_score_bestgame, check_user, get_rank, Rank};

use teloxide::payloads::GetMe;
use teloxide::{prelude::*, utils::command::BotCommands, types::*, dispatching::dialogue::*};

mod generate_photo;

use generate_photo::{generate_photo};

use generate_photo::DataPhoto;

use request_for_database::{Database, ProfileOsu};

use connect_database::connect_db;




// создания перечисления команд, используемых ботов
#[derive(BotCommands, Clone)]
#[command(rename_rule = "lowercase", description = "Команды, поддерживаемые ботом")]
enum Command {
    #[command(description = "Доступные команды")]
    Start,
    
}

// выделение памяти для стейтов в диалоге
type TypePartDialogue = Dialogue<State, InMemStorage<State>>;


type HandlerResult = Result<(), Box<dyn std::error::Error + Send + Sync>>;


// создание перечисления для хранение типов стейтов
#[derive(Clone, Default)]
enum State {
    #[default]
    StartMenu,
    InputGameMode,
    InputName {
        game_mode: String,
    },
    AddProfile

}

use std::default;
use std::sync::Arc;


#[tokio::main]
async fn main() {


    // установка нужного криптопровайдера
    rustls::crypto::ring::default_provider().install_default().expect("Не удалось инициализировать криптопровайдер");


    // импортирование наших енв переменных в проект (токен бота, форму логов, клиент айди и токен апи от осу)
    dotenvy::dotenv().ok();
    pretty_env_logger::init();
    log::info!("Your bot is starting...");

    let bot = Bot::from_env();

    let db = Arc::new(connect_db().await.unwrap());

    let notify_bot = bot.clone();

    let notify_db = Arc::clone(&db);


    // создание обработчика, который фильтрует сообщения в зависимости от стейтов
    // в барнчах нужно будет крайне аккуратным, т.к они выполняются по порядку
    let schema = Update::filter_message()
    .enter_dialogue::<Message, InMemStorage<State>, State>()
    .branch(dptree::entry().filter_command::<Command>().endpoint(command_handler))
    
    .branch(dptree::case![State::StartMenu].endpoint(start))
    .branch(dptree::case![State::AddProfile].endpoint(add_profile))
    .branch(dptree::case![State::InputGameMode].endpoint(input_game_mode))
    .branch(dptree::case![State::InputName { game_mode }].endpoint(input_name));


    // создаем задачу, чтобы мы могли присылать уведомления в фоне, не мешая другим процессам
    tokio::spawn(async move  {

        // создаем таймер
        let mut cooldown = tokio::time::interval(std::time::Duration::from_secs(3600));


        // создаем бесконечный цикл с куладуном
        loop {

            // сам таймер
            cooldown.tick().await;

            //вызваем функцию, т.к она должна возвращать HanlerResult, то делаем конструкцию if let Err
            if let Err(e) = send_notifications(notify_bot.clone(), Arc::clone(&notify_db,)).await {
                eprintln!("Возникла ошибка, {}", e)
            }
        
        }
            

    });
    //.branch(
    //dptree::case![State::AddProfile].endpoint(add_profile));
    


    //собирает бота с помощью обработчика и соединения к апи телеграмма
    Dispatcher::builder(bot, schema)
    .dependencies(dptree::deps![InMemStorage::<State>::new(), db])
    .build()
    .dispatch()
    .await;

    
}


// создание первой клавиаатуры, которая встречает при вводе команды /start
fn make_keyboard() -> KeyboardMarkup {
    
    let btn1 = KeyboardButton::new("Посмотреть профиль");
    let btn2 = KeyboardButton::new("Помощь");
    let btn3 = KeyboardButton::new("Добавить отслеживаемый профиль");

    let keyboard = vec![
        vec![btn1, btn2],
        vec![btn3]
    ];
    KeyboardMarkup::new(keyboard).resize_keyboard()

}



// создание клавиатуры, которая нужна для обработки соответсвующего гейммода в осу,
//  чтобы пользователю не нужно было вводить вручную(если не указыf

fn make_keyboard_profile() -> KeyboardMarkup {
    
    let btn1 = KeyboardButton::new("Осу!стандарт");
    
    let btn2 = KeyboardButton::new("Осу!мания");

    let btn3 = KeyboardButton::new("Осу!катч");

    let btn4 = KeyboardButton::new("Осу!тайко");

    let btn5 = KeyboardButton::new("Посмотреть статистику в любимом режиме");

    let keyboard = vec![
        vec![btn1, btn2],
        vec![btn3, btn4],
        vec![btn5],
    ];
    
    KeyboardMarkup::new(keyboard).resize_keyboard()
}

// функция, обрабатывающая команды
async fn command_handler(bot: Bot, msg: Message, cmd: Command, db: Arc<Database>) -> HandlerResult {

    // прикрепляем клавиатуру к переменной
    let my_keyboard = make_keyboard();


    // обрабатываются команды cmd = Command
    match cmd {
        Command::Start => {
            let user_id = msg.chat.id.0;
            if !db.check_user(user_id).await? {
                db.add_user(user_id).await?;
            }
             bot.send_message(msg.chat.id, Command::descriptions().to_string()).reply_markup(my_keyboard)
            .await?; }
    };
    
    Ok(())
}


// функция, обрабатывающая ввод с нашей клавиатуры
async fn start(bot: Bot, msg: Message, dialogue: TypePartDialogue, db: Arc<Database>) -> HandlerResult {

    

    // также прикрепляем клавиатуру к переменной
    let keyboard_start = make_keyboard_profile();
    

    // проверяем, отправил ли нам пользователь текст или фотографию
    if let Some(text) = msg.text() {
        match text {
            "Посмотреть профиль" => { bot.send_message(msg.chat.id, "Выберите режим игры, в котором вы хотите посмотреть статистику профиля").reply_markup(keyboard_start).await?;
             dialogue.update(State::InputGameMode).await?; },

            "Добавить отслеживаемый профиль" => {
                bot.send_message(msg.chat.id, "Введите ник своего профиля в осу").await?;
                dialogue.update(State::AddProfile).await?;

            },

            _ => {},
        }
    }
    Ok(())
        
}


// добавление профиля осу к тг(к бд)
async fn add_profile(bot: Bot, msg: Message, dialogue: TypePartDialogue, db: Arc<Database>) -> HandlerResult {
    if let Some(nickname) = msg.text() {
        let check_user = check_user(nickname).await?;
        if check_user {
            db.add_username(msg.chat.id.0, nickname.to_string()).await?;
            let rank = get_rank(nickname).await?;

            let send_data = ProfileOsu {
                username : nickname.to_string(),
                global_rank : rank.global_rank,
                country_rank : rank.country_rank,
            }; 

            if !db.check_user_osu(nickname.to_string()).await? {

                db.add_user_osu(send_data).await?;

            }

            bot.send_message(msg.chat.id,"Ваш профиль был успешно добавлен").await?;

            dialogue.update(State::StartMenu).await?;
        }
        else {
            bot.send_message(msg.chat.id, "Введите корректное имя пользователя 1").await?;
            dialogue.update(State::StartMenu).await?;
            
        }
    }
    else {
        bot.send_message(msg.chat.id, "Пришлите свое имя ользователя").await?;
        dialogue.update(State::StartMenu).await?;
        
    }

    dialogue.exit().await?;
    Ok(())

}
// функция, обрабатывающая гейм мод игрока
async fn input_game_mode (bot: Bot, msg: Message, dialogue: TypePartDialogue) -> HandlerResult {

    // проверяем, отправил ли нам пользователь текст или фотографию
    if let Some(text) = msg.text() {
        match text {
            "Посмотреть статистику в любимом режиме" => { bot.send_message(msg.chat.id, "Отлично, теперь введите ваш ник в осу").await?;
            dialogue.update(State::InputName { game_mode : "MyLoveGameMode".to_string() }).await?; }

            "Осу!стандарт" => { bot.send_message(msg.chat.id, "Отлично, теперь введите ваш ник в осу").await?;
            dialogue.update(State::InputName { game_mode : "osu!std".to_string() }).await?; },

            "Осу!мания" => { bot.send_message(msg.chat.id, "Отлично, теперь введите ваш ник в осу").await?;
            dialogue.update(State::InputName { game_mode : "osu!mania".to_string() }).await?; },

            "Осу!тайко" => { bot.send_message(msg.chat.id, "Отлично, теперь введите ваш ник в осу").await?;
            dialogue.update(State::InputName { game_mode : "osu!taiko".to_string()}).await?; },

            "Осу!катч" => { bot.send_message(msg.chat.id, "Отлично, теперь введите ваш ник в осу").await?;
            dialogue.update(State::InputName { game_mode : "osu!catch".to_string() }).await?; },

            _ => { bot.send_message(msg.chat.id, "Ошибка, введите корректный режим").await?;
                   dialogue.update(State::InputGameMode).await?; },
        }
    }

    // обрабатывает ошибку(она о приоре никогда не случится)
    else {
        bot.send_message(msg.chat.id, "Ошибка").await?;
        dialogue.update(State::InputGameMode).await?;
    }
    
    
    Ok(())
}


//обработка юзер нейма пользователя и вывод сообщения
async fn input_name(bot: Bot, msg: Message, dialogue: TypePartDialogue, game_mode: String ) -> HandlerResult {
    let my_keyboard = make_keyboard();
    if let Some(username) = msg.text() {
        match game_mode.as_str() {
            "osu!std" => match parsing_scores(&username, &game_mode).await {
                Ok(stats) => {
                    // создаем переменные для их дальнейшего передачи в другой синхронный поток
                    let generate_data = DataPhoto {
                        
                        nickname : username.to_string(),
                        
                        global_rank : stats.global_rank.to_string(),
                        
                        country_rank : stats.country_rank.to_string(),
                        
                        pp : stats.pp.to_string(),
                        
                        avatar_url : stats.avatar_url,

                        gamemode : game_mode.clone(),

                        country : stats.country

                    };
                    // создает синхронный поток для нашей функции, который закроется после выполнения команды
                    let path_photo_generate = tokio::task::spawn_blocking(move || {
                        generate_photo(generate_data)
                    });
                    // достаем байты изоображения, которые были получены синхронным потоком
                    let path_photo = path_photo_generate.await.unwrap();
                    // обрабатываем резалт от generate_photo
                    match path_photo {
                        Ok(memory_photo) => { let load_photo = InputFile::memory(memory_photo);
                            bot.send_photo(msg.chat.id, load_photo).caption(format!("Профиль игрока {}", &username)).reply_markup(my_keyboard).await?
                        },
                        Err(e) => bot.send_message(msg.chat.id, format!("Ошибка, не удалось сгенерировать изоображение, {}", e)).await?

                    }
                }
                Err(e) => bot.send_message(msg.chat.id, format!("Ошибка, профиль не найден \n
                Код ошибки: {}", e)).reply_markup(my_keyboard).await?,
            },
            "osu!mania" => match parsing_scores(&username, &game_mode).await {
                Ok(stats) => {
                    // создаем переменные для их дальнейшего передачи в другой синхронный поток
                    let generate_data = DataPhoto {
                        
                        nickname : username.to_string(),
                        
                        global_rank : stats.global_rank.to_string(),
                        
                        country_rank : stats.country_rank.to_string(),
                        
                        pp : stats.pp.to_string(),
                        
                        avatar_url : stats.avatar_url,

                        gamemode : game_mode.clone(),

                        country : stats.country

                    };
                    // создает синхронный поток для нашей функции, который закроется после выполнения команды
                    let path_photo_generate = tokio::task::spawn_blocking(move || {
                        generate_photo(generate_data)
                    });
                    // достаем байты изоображения, которые были получены синхронным потоком
                    let path_photo = path_photo_generate.await.unwrap();
                    // обрабатываем резалт от generate_photo
                    match path_photo {
                        Ok(memory_photo) => { let load_photo = InputFile::memory(memory_photo);
                            bot.send_photo(msg.chat.id, load_photo).caption(format!("Профиль игрока {}", &username)).reply_markup(my_keyboard).await?
                        },
                        Err(e) => bot.send_message(msg.chat.id, format!("Ошибка, не удалось сгенерировать изоображение, {}", e)).await?

                    }
                }
                Err(e) => bot.send_message(msg.chat.id, format!("Ошибка, профиль не найден \n
                Код ошибки: {}", e)).reply_markup(my_keyboard).await?,
            },
            "osu!catch" => match parsing_scores(&username, &game_mode).await{
                Ok(stats) => {
                    // создаем переменные для их дальнейшего передачи в другой синхронный поток
                    let generate_data = DataPhoto {
                        
                        nickname : username.to_string(),
                        
                        global_rank : stats.global_rank.to_string(),
                        
                        country_rank : stats.country_rank.to_string(),
                        
                        pp : stats.pp.to_string(),
                        
                        avatar_url : stats.avatar_url,

                        gamemode : game_mode.clone(),

                        country : stats.country
                    };    

                    // создает синхронный поток для нашей функции, который закроется после выполнения команды
                    let path_photo_generate = tokio::task::spawn_blocking(move || {
                        generate_photo(generate_data)
                    });
                    // достаем байты изоображения, которые были получены синхронным потоком
                    let path_photo = path_photo_generate.await.unwrap();
                    // обрабатываем резалт от generate_photo
                    match path_photo {
                        Ok(memory_photo) => { let load_photo = InputFile::memory(memory_photo);
                            bot.send_photo(msg.chat.id, load_photo).caption(format!("Профиль игрока {}", &username)).reply_markup(my_keyboard).await?
                        },
                        Err(e) => bot.send_message(msg.chat.id, format!("Ошибка, не удалось сгенерировать изоображение, {}", e)).await?

                    }
                }
                Err(e) => bot.send_message(msg.chat.id, format!("Ошибка, профиль не найден \n
                Код ошибки: {}", e)).reply_markup(my_keyboard).await?,
            },
            "osu!taiko" => match parsing_scores(&username, &game_mode).await{
                Ok(stats) => {
                    // создаем переменные для их дальнейшего передачи в другой синхронный поток
                    let generate_data = DataPhoto {
                        
                        nickname : username.to_string(),
                        
                        global_rank : stats.global_rank.to_string(),
                        
                        country_rank : stats.country_rank.to_string(),
                        
                        pp : stats.pp.to_string(),
                        
                        avatar_url : stats.avatar_url,

                        gamemode : game_mode.clone(),

                        country : stats.country
                    };    

                    // создает синхронный поток для нашей функции, который закроется после выполнения команды
                    let path_photo_generate = tokio::task::spawn_blocking(move || {
                        generate_photo(generate_data)
                    });
                    // достаем байты изоображения, которые были получены синхронным потоком
                    let path_photo = path_photo_generate.await.unwrap();
                    // обрабатываем резалт от generate_photo
                    match path_photo {
                        Ok(memory_photo) => { let load_photo = InputFile::memory(memory_photo);
                            bot.send_photo(msg.chat.id, load_photo).caption(format!("Профиль игрока {}", &username)).reply_markup(my_keyboard).await?
                        },
                        Err(e) => bot.send_message(msg.chat.id, format!("Ошибка, не удалось сгенерировать изоображение, {}", e)).await?

                    }
                }
                Err(e) => bot.send_message(msg.chat.id, format!("Ошибка, профиль не найден \n
                Код ошибки: {}", e)).reply_markup(my_keyboard).await?,
            },
            "MyLoveGameMode" => match pars_score_bestgame(&String::from(username)).await {
                Ok(stats) => {
                    // создаем переменные для их дальнейшего передачи в другой синхронный поток
                    let generate_data = DataPhoto {
                        
                        nickname : username.to_string(),
                        
                        global_rank : stats.global_rank.to_string(),
                        
                        country_rank : stats.country_rank.to_string(),
                        
                        pp : stats.pp.to_string(),
                        
                        avatar_url : stats.avatar_url,

                        gamemode : game_mode.clone(),

                        country : stats.country
                    };    

                    // создает синхронный поток для нашей функции, который закроется после выполнения команды
                    let path_photo_generate = tokio::task::spawn_blocking(move || {
                        generate_photo(generate_data)
                    });
                    // достаем байты изоображения, которые были получены синхронным потоком
                    let path_photo = path_photo_generate.await.unwrap();
                    // обрабатываем резалт от generate_photo
                    match path_photo {
                        Ok(memory_photo) => { let load_photo = InputFile::memory(memory_photo);
                            bot.send_photo(msg.chat.id, load_photo).caption(format!("Профиль игрока {}", &username)).reply_markup(my_keyboard).await?
                        },
                        Err(e) => bot.send_message(msg.chat.id, format!("Ошибка, не удалось сгенерировать изоображение, {}", e)).await?

                    }
                },
                Err(e) => bot.send_message(msg.chat.id, format!("Ошибка, игрок не найден {}", e)).await?
            },
            _ => bot.send_message(msg.chat.id, "Неизвестный режим игры").await?,
            
        };
    };
    dialogue.exit().await?;

    Ok(())
}

// функция для рассылки уведомлений
async fn send_notifications(bot: Bot, db: Arc<Database>) -> HandlerResult {


    // получаем вектор всех пользователей осу в дб
    let vec_player = db.get_user_osu().await?;



    // перебираем полученных пользователей осу
    for player in vec_player {

        // берем все необходимые данные
        let current_rank = get_rank(&player.username).await?;

        let before_rank = Rank {
            global_rank: player.global_rank,
            country_rank: player.country_rank,
        };
        

        // получаем user_id, привязанный к профилю тг по нику в осу
        let users = db.get_user_id(player.username.clone()).await?;


        // удаляем, если пользователь осу не привязан ни к какому пользователю бота
        if users.is_empty() {
            db.delete_osu_profile(player.username.clone()).await?;
        }

        // проверяем, нужно присылать уведомления или нет
        if current_rank.global_rank != before_rank.global_rank {
            let new_data = ProfileOsu {

                username : player.username,

                global_rank : current_rank.global_rank,

                country_rank : current_rank.country_rank,
            };

            // обновляем данные
            db.update_data(new_data).await?;

            // рассылаем уведомления
            if current_rank.country_rank != before_rank.country_rank {

                // перебираем всех пользователей, к которым подвязан никнейм
                for user in users {
                    let user_id = ChatId(user);
                    
                    // получаем их active(нужно, чтобы предотварить создание ошибок)
                    let active = db.get_active(user).await?;

                    // сама рассылка(если пользователь заблокировал бота, то активность перейдет в 0)
                    if current_rank.country_rank < before_rank.country_rank && active == 1 {
                        if let Err(_) = bot.send_message(user_id, format!("📈 Твой рейтинг повысился!\n\
                        🌍 Global: **#{} → #{}**\n\
                        🇷🇺 Country: **#{} → #{}**\n\
                        Отличный прогресс!", before_rank.global_rank, current_rank.global_rank,
                        before_rank.country_rank, current_rank.country_rank)).await {
                            db.set_active(user).await?;
                        }
                    }


                    if current_rank.country_rank > before_rank.country_rank && active == 1 {
                        
                        // сама рассылка(если пользователь заблокировал бота, то активность перейдет в 0)

                        if let Err(_) = bot.send_message(user_id, format!("📉 Твой рейтинг понизился!\n\
                        🌍 Global: **#{} → #{}**\n\
                        🇷🇺 Country: **#{} → #{}**", before_rank.global_rank, current_rank.global_rank,
                        before_rank.country_rank, current_rank.country_rank)).await {
                            db.set_active(user).await?;
                        }

                    }
                }

            }
            else {
                // перебираем всех пользователей, к которым подвязан никнейм
                for user in users {
                    let user_id = ChatId(user);
                    
                     // сама рассылка(если пользователь заблокировал бота, то активность перейдет в 0)

                    let active = db.get_active(user).await?;
                    if current_rank.global_rank < before_rank.global_rank && active == 1{
                        if let Err(_) = bot.send_message(user_id, format!("📈 Твой рейтинг повысился!\n\
                        🌍 Global: **#{} → #{}**\n\
                        🇷🇺 Country: **#{}**\n\
                        Отличный прогресс!", before_rank.global_rank, current_rank.global_rank, current_rank.country_rank)).await {
                            db.set_active(user).await?;
                        }
                    }
                     // сама рассылка(если пользователь заблокировал бота, то активность перейдет в 0)

                    if current_rank.global_rank > before_rank.global_rank && active == 1 {
                        if let Err(_) = bot.send_message(user_id, format!("📉 Твой рейтинг понизился!\n\
                        🌍 Global: **#{} → #{}**\n\
                        🇷🇺 Country: **#{}**", before_rank.global_rank, current_rank.global_rank, current_rank.country_rank)).await {
                            db.set_active(user).await?;
                        }
                    }

             
                }
            }

        }



    }

    Ok(())
}



    // if let Some(text) = msg.text() {
        //    log::info!("Username is {}", text);
          //  match parsing_scores(String::from(text)).await {
            //    Ok(pp) => bot.send_message(msg.chat.id, format!("Ваш общие очки пп в осу мании составляют {}", pp)).await?,
              //  Err(e) => bot.send_message(msg.chat.id, format!("Ошибка, в профиле нету статистики об осу мании {}", e)).await?,
           // };