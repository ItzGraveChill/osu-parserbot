use std::env;
use image::{Rgba, RgbaImage, open, load_from_memory, DynamicImage, imageops, ImageFormat};
use ab_glyph::{point, Font, FontRef, FontVec, PxScale, ScaleFont, OutlinedGlyph, InvalidFont};
use std::io::{Cursor};
use std::path::Path;
use imageproc::rect::Rect;
use imageproc::drawing::{draw_cross_mut};


use rand::prelude::*;

const COLOUR : (u8, u8, u8, u8) = (255, 255, 255, 255);


pub struct DataPhoto {

    pub nickname: String,
    
    pub pp: String,

    pub avatar_url : String,

    pub country: String,

    pub country_rank : String,

    pub global_rank : String,

    pub gamemode: String,
}


pub fn unzip_font() -> FontVec {
    
    let path_font : String = env::var("FONT_PATH").expect("путь с шрифтом в файле .env не найден");

    let data = std::fs::read(&path_font).unwrap();

    let font = FontVec::try_from_vec(data).unwrap_or_else(|_| {
        panic!("Не удалось распаковать шрифт");
    });

    font

}


    
pub fn mk_outline(size : f32, text : &str, position_x: f32, position_y: f32) -> Vec<OutlinedGlyph> {

        let size_font = PxScale::from(size);

        let font = unzip_font();

        let scaled_font = font.as_scaled(size_font);

        let input_text = text;

        let mut x = position_x;

        let mut glyphs = Vec::new();

        for symbol in input_text.chars() {
                    
            let glyph_id = scaled_font.glyph_id(symbol);

            glyphs.push(glyph_id.with_scale_and_position(scaled_font.scale(), point(x, position_y)));

            x += scaled_font.h_advance(glyph_id)

                    
        }



        let outline: Vec<_> = glyphs
        .into_iter()
        .filter_map(|g| font.outline_glyph(g))
        .collect();

        outline


            
}







pub fn generate_path() -> String {
    // let mut img = RgbaImage::new(1200, 400);

    let chars = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut rng_name = rand::rng();

    let name_file: String = (0..8)
    .map(|_| *chars.choose(&mut rng_name).unwrap() as char)
    .collect();

    let file_name_path = format!("img/{name_file}.png");


    // img.save(&file_name_path).unwrap();
    file_name_path
}

pub fn create_png() -> String {

    let path_file = generate_path();

    let image = open("img/sample.png").unwrap().to_rgba8();

    // let red   = Rgba([255u8, 0u8,   0u8, 255u8]);

    // let green = Rgba([0u8,   255u8, 0u8, 255u8]);

    // let blue  = Rgba([0u8,   0u8,   255u8, 255u8]);

    // let white = Rgba([255u8, 255u8, 255u8, 255u8]);


    // draw_cross_mut(&mut image, green, 25, 25);

    image.save(&path_file).unwrap();
    path_file

}


pub fn generate_photo(Data: DataPhoto)
 -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync + 'static >> {

    dotenvy::dotenv().ok();

    // rustls::crypto::ring::default_provider().install_default().expect("Не удалось инициализировать криптопровайдер");

    // let path_sample = create_png();


    let nickname = mk_outline(55.0, &Data.nickname, 525.0, 370.0);

    let global_rank = mk_outline(75.0, &format!("#{}", Data.global_rank), 1200.0, 375.0);

    let country_rank = mk_outline(75.0, &format!("#{}", Data.country_rank), 1610.0, 375.0);

    let country = mk_outline(65.0,&Data.country, 535.0 , 255.0);

    let pp  = mk_outline(50.0, &format!("{} pp", Data.pp), 530.0, 480.0);

    let avatar_url = &Data.avatar_url;

    let create_request = reqwest::blocking::get(avatar_url)?.bytes()?.to_vec();

    let bytesimage_avatar = load_from_memory(&create_request)?;

    let mut image_avatar = bytesimage_avatar.to_rgba8();







    // генерируем путь к изоображению
    // let path_font : String = env::var("FONT_PATH").expect("путь с шрифтом в файле .env не найден");

    // читаем путь к файлу
    // let data = std::fs::read(&path_font).unwrap();
    
    // распаковываем шрифт и перемещаем его в вектор
    // let font = FontVec::try_from_vec(data).unwrap_or_else(|_| {
    //     panic!("не удалость распаковать шрифт из файла")
    // });



    // размер шрифта
    // let val_scale_font = PxScale::from(100.0);


    // применяем размер
    // let scaled_font = font.as_scaled(val_scale_font);


    // наш текст для кратинки
    // let text = "Nickname";


    // создаем перменную для глифов(сама отрисовка шрифта)
    



    // let mut x = 440.0;

    // создаем правила для текста
    // for symbol in text.chars() {
    //    let glyph_id = scaled_font.glyph_id(symbol);

    //    println!("{symbol:?} -> glyph_id {:?}, advance{}", glyph_id, scaled_font.h_advance(glyph_id));


    //    glyphs.push(glyph_id.with_scale_and_position(scaled_font.scale(), point(x, 330.0)));

    //    x += scaled_font.h_advance(glyph_id);
    // }


    // начинаем отрисовывать границу
    // let outlined : Vec<_> = glyphs
    // .into_iter()
    // .filter_map(|g| font.outline_glyph(g))
    // .collect();

    // задает границы контейнера(!!!мин икс и мин игрик только относительно контейнера)
    // let Some(all_px_bounds) = outlined.iter()
    // .map(|g| g.px_bounds())
    // .reduce(|mut b, next| {
        // b.min.x = b.min.x.min(next.min.x);
        // b.max.x = b.max.x.max(next.max.x);
        // b.min.y = b.min.y.min(next.min.y);
        // b.max.y = b.max.y.max(next.max.y);
        // b
    // })
    // else {
       // println!("Не удалость обработать глифы!");
       // return Ok(());
    // };
    
    // открываем изоображение, которое редактируем
    let mut image = match Data.gamemode.as_str() {

        "osu!std" => image::open("img/sample_osu.png")?.to_rgba8(),

        "osu!mania" => image::open("img/sample_mania.png")?.to_rgba8(),

        "osu!taiko" => image::open("img/sample_taiko.png")?.to_rgba8(),

        "osu!catch" => image::open("img/sample_catch.png")?.to_rgba8(),

        _ => image::open("img/sample_osu.png")?.to_rgba8(),

    }; //image::open("img/sample.png")?.to_rgba8();

    let list_glyphs = vec![nickname, global_rank, country_rank, pp, country];

    for outlined in list_glyphs {

        for glyph in outlined {

            let bounds = glyph.px_bounds();
            // тут ставим именно баундс, потому что нам нужны координаты самого глифа, а не контейнера

            let pos_left = bounds.min.x.round() as u32;
        
            let pos_top = bounds.min.y.round() as u32;

            glyph.draw(|x, y, v|  {

                if v >= 0.5 {
                    let px = image.get_pixel_mut(pos_left + x, pos_top + y);


                    *px = Rgba([
                        COLOUR.0,
                        COLOUR.1,
                        COLOUR.2,
                        (v * 255.0) as u8,
                    ]);
                }
            });
        }
    }

    let center_avatar_x: i32 = 128;

    let center_avatar_y: i32 = 128; 


    // алгоритм для отрисовки круглых границ у аватарки

    for pixel in image_avatar.enumerate_pixels_mut() {

        // mr в данном случае мнимый радиус, который мы мысленно проводим из центра
        let mr_x = pixel.0;

        let mr_y = pixel.1;

        // здесь мы проверяем математическое условие (x - x0)*2 + (y - y0)*2 > R*2 (проверка, входит ли точка в окружность или нет)
        if (center_avatar_x - mr_x as i32) * (center_avatar_x - mr_x as i32)
         + (center_avatar_y - mr_y as i32) * (center_avatar_y - mr_y as i32) > 16384 {
            pixel.2[3] = 0;
        }
    }










    imageops::overlay(&mut image, &image_avatar, 110, 215);
    

    let mut image_bytes = Vec::new();
    image.write_to (
        &mut std::io::Cursor::new(&mut image_bytes),
        image::ImageFormat::Png,
    )?;

    Ok(image_bytes)
    
    




}