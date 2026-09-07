mod songs_date;
mod functions;

use macroquad::prelude::*;
use songs_date::*;
use functions::*;

const ITEM_HEIGHT: f32 = 70.0;

struct SongSelect {
    songs: Vec<Song>,
    selected: usize,
    scroll: f32,
    target_scroll: f32,
    repeat_timer: f32,
    repeating: bool,
}

fn window_conf() -> Conf {
    Conf {
        window_title: "4k Rhythm 0.1.0".to_owned(),
        fullscreen: true,
        sample_count: 1,
        ..Default::default()
    }
}


enum Scene {
    Title, Select, Playing, Result, Setting, Credits, 
}

#[macroquad::main(window_conf)]
async fn main() {
    println!("main start");
    //let splash_logo = load_texture("");
    for _ in 0..119 {
        clear_background(DARKGRAY);
        let text = measure_text("Made by WFJax", None, 32, 1.0);
        draw_text("Made by WFJax", screen_width() / 2.0 - text.width / 2.0, screen_height() / 2.0 - text.height, 32.0, WHITE);
        let text2 = measure_text("Enter to skip", None, 16, 1.0);
        draw_text("Enter to skip",screen_width() - text2.width - 16.0, screen_height() - text2.height -16.0, 16.0, WHITE);
        if is_key_pressed(KeyCode::Enter){
            break;
        }
        next_frame().await;
    }
    for _ in 120..239 {
        clear_background(DARKGRAY);
        let text = measure_text("Powered by Macroquad", None, 32, 1.0);
        draw_text("Powered by Macroquad", screen_width() / 2.0 - text.width / 2.0, screen_height() / 2.0 - text.height, 32.0, WHITE);
        let text2 = measure_text("Enter to skip", None, 16, 1.0);
        draw_text("Enter to skip",screen_width() - text2.width - 16.0, screen_height() - text2.height -16.0, 16.0, WHITE);
        if is_key_pressed(KeyCode::Enter){
            break;
        }
        next_frame().await;
    }    
    let mut scene = Scene::Title;
    let setting_texture = load_texture("asset/設定ツールの無料アイコン 10.png").await.unwrap();
    let plemol_exlight = load_ttf_font("/home/user1/fourken_rhythm_test/asset/PlemolJPConsoleHS-ExtraLight.ttf").await.expect("error on loading fonts");
    loop {
        match scene {
            Scene::Title => {
                clear_background(BLACK);
                draw_text("4k rhythm", screen_width() * 0.5 - measure_text("4k rhythm", None, 48, 1.0).width / 2.0, screen_height() * 0.3 , 48.0, LIGHTGRAY);
                draw_text("Press space key", screen_width() * 0.5 - measure_text("Press space key", None, 24, 1.0).width / 2.0, screen_height() * 0.6, 24.0, WHITE);
                if is_key_pressed(KeyCode::Space){
                    scene = Scene::Select;
                }
                if button(screen_width() - 56.0, 24.0, 24.0, 24.0, 0,  None, Some(&setting_texture),None, WHITE){
                    scene = Scene::Setting;
                }
                let exit = measure_text("Exit", None, 16, 1.0);
                if button(32.0, 32.0, exit.width + 5.0 * 2.0, exit.height + 5.0 * 2.0, 16, Some("Exit"), None, Some(&plemol_exlight), WHITE){
                    println!("Exit button clicked");
                    break;
                }
            }
            Scene::Select => {
                let go_back= measure_text("Go back", None, 16, 1.0);
                if button(24.0, 48.0, go_back.width + 5.0 * 2.0, go_back.height + 5.0 * 2.0, 16, Some("Go back"), None, Some(&plemol_exlight), WHITE){
                    scene = Scene::Title;
                }
                let songs = load_song();
                let mut select = SongSelect {songs, selected: 0, scroll: 0.0, target_scroll: 0.0, repeat_timer: 0.0, repeating: false};
                clear_background(WHITE);
                let list_width = screen_width() * 0.35;
                let center_y = screen_height() / 2.0;
                if is_key_pressed(KeyCode::Up) {
                    if select.selected > 0 {
                        select.selected -= 1;
                    }
                }
                if is_key_down(KeyCode::Up) {
                    select.repeat_timer += get_frame_time();
                    let interval = if select.repeating { 0.05 } else { 0.30 };
                    if select.repeat_timer >= interval {
                        select.repeat_timer = 0.0;
                        select.repeating = true;
                        if select.selected > 0 {
                            select.selected -= 1;
                        }
                    }
                }
                if is_key_released(KeyCode::Up) {
                    select.repeat_timer = 0.0;
                    select.repeating = false;
                }
                if is_key_pressed(KeyCode::Down) {
                    if select.selected + 1 < select.songs.len() {
                        select.selected += 1;
                    }
                }
                if is_key_down(KeyCode::Down) {
                    select.repeat_timer += get_frame_time();
                    let interval = if select.repeating { 0.05 } else { 0.30 };
                    if select.repeat_timer >= interval {
                        select.repeat_timer = 0.0;
                        select.repeating = true;
                        if select.selected + 1 < select.songs.len() {
                            select.selected += 1;
                        }
                    }
                }
                if is_key_released(KeyCode::Down) {
                    select.repeat_timer = 0.0;
                    select.repeating = false;
                }
                select.target_scroll = select.selected as f32;
                select.scroll += (select.target_scroll - select.scroll) * 0.15;
                for (i, song) in select.songs.iter().enumerate() {
                    let y = center_y + ((i as f32 - select.scroll) * ITEM_HEIGHT);
                    if y < -ITEM_HEIGHT || y > screen_height() + ITEM_HEIGHT {
                        continue;
                    }
                    let selected = i == select.selected;
                    let color = if selected {
                        BLACK
                    } else {
                        BLACK
                    };
                    draw_rectangle(20.0, y - 30.0, list_width - 40.0, 60.0, color,);
                    draw_text(&song.title, 40.0, y + 10.0, 32.0, WHITE,);
                }
        // Center cursor
        draw_rectangle_lines(10.0,center_y - 40.0, list_width - 20.0, 80.0, 3.0, RED,);
        // Song date
        let info_x = list_width + 20.0;
        let song = &select.songs[select.selected];
        draw_text( &song.title, info_x, 80.0, 40.0, BLACK,);
        draw_text( &format!("No. {}", song.number), info_x, 130.0, 28.0, BLACK,);
        draw_text( &format!("Composer: {}", song.composer), info_x, 180.0, 28.0, BLACK);
        draw_text( &format!("Charter: {}", song.charter), info_x, 230.0, 28.0, BLACK,);
        draw_text( "Difficulty", info_x, 300.0, 30.0, BLUE,);
        for (i, level) in song.difficulty.iter().enumerate() {
            draw_text( &format!("Lv{} : {}", i + 1, level), info_x + 20.0, 350.0 + i as f32 * 40.0, 28.0, WHITE,);
        }
        let exit = measure_text("Exit", None, 16, 1.0);
        if button(screen_width() - 64.0, screen_height() - 64.0, exit.width + 5.0 * 2.0, exit.height + 5.0 * 2.0, 16, Some("Exit"), None, Some(&plemol_exlight), WHITE){
            println!("Exit button clicked");
            break;
        }
        next_frame().await;
            }
            Scene::Playing => {
                draw_text("test", 24.0, 24.0, 12.0, BLACK);
            }
            Scene::Result => {
                draw_text("test", 24.0, 24.0, 12.0, BLACK);
            }
            Scene::Setting => {
                draw_text("test", 24.0, 24.0, 12.0, BLACK);
                let credits= measure_text("Credits", None, 16, 1.0);
                if button(80.0, 40.0, credits.width + 5.0 * 2.0 , credits.height + 5.0 * 2.0 , 16 ,Some("Credits"), None, Some(&plemol_exlight), WHITE){
                    scene = Scene::Credits;
                }
                let go_back= measure_text("Go back", None, 16, 1.0);
                if button(24.0, 40.0, go_back.width + 5.0 * 2.0, go_back.height + 5.0 * 2.0, 16, Some("Go back"), None, Some(&plemol_exlight), WHITE){
                    scene = Scene::Title;
                }
            }
            Scene::Credits => {
                draw_text("Credits", 20.0, 32.0, 24.0, BLACK);
                draw_text("Icons", 40.0, 60.0, 18.0, BLACK);
                draw_text("Setting - https://icon-rainbow.com/設定ツールのアイコン-10/", 60.0, 80.0, 16.0, BLACK);
                let go_back= measure_text("Go back", None, 16, 1.0);
                if button(24.0, 48.0, go_back.width + 5.0 * 2.0, go_back.height + 5.0 * 2.0, 16, Some("Go back"), None, Some(&plemol_exlight), WHITE){
                    scene = Scene::Setting;
                }
            }
        }
    next_frame().await;
    }
}
