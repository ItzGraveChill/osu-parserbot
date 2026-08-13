mod osuparser;

use osuparser::{parsing_scores, pars_score_bestgame};

use teloxide::{prelude::*, utils::command::BotCommands, types::*, dispatching::dialogue::*};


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
    }

}


#[tokio::main]
async fn main() {

    // установка нужного криптопровайдера
    rustls::crypto::ring::default_provider().install_default().expect("Не удалось инициализировать криптопровайдер");


    // импортирование наших енв переменных в проект (токен бота, форму логов, клиент айди и токен апи от осу)
    dotenvy::dotenv().ok();
    pretty_env_logger::init();
    log::info!("Your bot is starting...");

    let bot = Bot::from_env();


    // создание обработчика, который фильтрует сообщения в зависимости от стейтов
    let schema = Update::filter_message()
    .enter_dialogue::<Message, InMemStorage<State>, State>()
    .branch(dptree::entry().filter_command::<Command>().endpoint(command_handler))
    .branch(dptree::case![State::StartMenu].endpoint(start))
    .branch(dptree::case![State::InputGameMode].endpoint(input_game_mode))
    .branch(dptree::case![State::InputName { game_mode }].endpoint(input_name));


    //собирает бота с помощью обработчика и соединения к апи телеграмма
    Dispatcher::builder(bot, schema)
    .dependencies(dptree::deps![InMemStorage::<State>::new()])
    .build()
    .dispatch()
    .await;

    
}


// создание первой клавиаатуры, которая встречает при вводе команды /start
fn make_keyboard() -> KeyboardMarkup {
    
    let btn1 = KeyboardButton::new("Посмотреть профиль");
    let btn2 = KeyboardButton::new("Помощь");

    let keyboard = vec![
        vec![btn1, btn2]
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
async fn command_handler(bot: Bot, msg: Message, cmd: Command) -> HandlerResult {

    // прикрепляем клавиатуру к переменной
    let my_keyboard = make_keyboard();


    // обрабатываются команды cmd = Command
    match cmd {
        Command::Start => { bot.send_message(msg.chat.id, Command::descriptions().to_string()).reply_markup(my_keyboard)
            .await?; }
    };
    
    Ok(())
}
async fn start(bot: Bot, msg: Message, dialogue: TypePartDialogue) -> HandlerResult {
    

    // также прикрепляем клавиатуру к переменной
    let keyboard_start = make_keyboard_profile();
    

    // проверяем, отправил ли нам пользователь текст или фотографию
    if let Some(text) = msg.text() {
        match text {
            "Посмотреть профиль" => { bot.send_message(msg.chat.id, "Выберите режим игры, в котором вы хотите посмотреть статистику профиля").reply_markup(keyboard_start).await?;
             dialogue.update(State::InputGameMode).await?; },

            _ => {},
        }
    }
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
            "osu!std" => match parsing_scores(&username, &game_mode).await{
                Ok(stats) => bot.send_message(msg.chat.id, format!("Информация об игроке {} \n
                Режим: осу!стандарт \n
                Страна: {} \n
                Ранг по миру: {} \n
                Ранг по стране: {} \n
                Общее кол-во пп: {}", username, stats.country, stats.global_rank, stats.country_rank, stats.pp )).reply_markup(my_keyboard).await?,
                Err(e) => bot.send_message(msg.chat.id, format!("Ошибка, профиль не найден \n
                Код ошибки: {}", e)).reply_markup(my_keyboard).await?,
            },
            "osu!mania" => match parsing_scores(&username, &game_mode).await{
                Ok(stats) => bot.send_message(msg.chat.id, format!("Информация об игроке {} \n
                Режим: осу!мания \n
                Страна: {} \n
                Ранг по миру: {} \n
                Ранг по стране: {} \n
                Общее кол-во пп: {}", username, stats.country, stats.global_rank, stats.country_rank, stats.pp )).reply_markup(my_keyboard).await?,
                Err(e) => bot.send_message(msg.chat.id, format!("Ошибка, профиль не найден \n
                Код ошибки: {}", e)).reply_markup(my_keyboard).await?,
            },
            "osu!catch" => match parsing_scores(&username, &game_mode).await{
                Ok(stats) => bot.send_message(msg.chat.id, format!("Информация об игроке {} \n
                Режим: осу!катч \n
                Страна: {} \n
                Ранг по миру: {} \n
                Ранг по стране: {} \n
                Общее кол-во пп: {}", username, stats.country, stats.global_rank, stats.country_rank, stats.pp )).reply_markup(my_keyboard).await?,
                Err(e) => bot.send_message(msg.chat.id, format!("Ошибка, профиль не найден \n
                Код ошибки: {}", e)).reply_markup(my_keyboard).await?,
            },
            "osu!taiko" => match parsing_scores(&username, &game_mode).await{
                Ok(stats) => bot.send_message(msg.chat.id, format!("Информация об игроке {} \n
                Режим: осу!тайко \n
                Страна: {} \n
                Ранг по миру: {} \n
                Ранг по стране: {} \n
                Общее кол-во пп: {}",username, stats.country, stats.global_rank, stats.country_rank, stats.pp )).reply_markup(my_keyboard).await?,
                Err(e) => bot.send_message(msg.chat.id, format!("Ошибка, профиль не найден \n
                Код ошибки: {}", e)).reply_markup(my_keyboard).await?,
            },
            "MyLoveGameMode" => match pars_score_bestgame(&String::from(username)).await {
                Ok(stats) => bot.send_message(msg.chat.id, format!("Информация об игроке {} \n
                Режим: {} \n
                Страна: {} \n
                Ранг по миру: {} \n
                Ранг по стране: {} \n
                Общее кол-во пп: {}", username, stats.gamemode, stats.country, stats.global_rank, stats.country_rank, stats.pp )).reply_markup(my_keyboard).await?,
                Err(e) => bot.send_message(msg.chat.id, format!("Ошибка, профиль не найден \n
                Код ошибки: {}", e)).reply_markup(my_keyboard).await?,
            },
            _ => bot.send_message(msg.chat.id, "Неизвестный режим игры").await?,
            
        };
    };
    dialogue.exit().await?;

    Ok(())
}



    // if let Some(text) = msg.text() {
        //    log::info!("Username is {}", text);
          //  match parsing_scores(String::from(text)).await {
            //    Ok(pp) => bot.send_message(msg.chat.id, format!("Ваш общие очки пп в осу мании составляют {}", pp)).await?,
              //  Err(e) => bot.send_message(msg.chat.id, format!("Ошибка, в профиле нету статистики об осу мании {}", e)).await?,
           // };