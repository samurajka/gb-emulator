mod debug;

use crate::debug::Debugger;

use gb_core::utils::{DISPLAY_BUFFER, SCREEN_HEIGHT, SCREEN_WIDTH};
use gb_core::cpu::Cpu;
use gb_core::io::Button;

use sdl3::event::{Event, EventType};
use sdl3::keyboard::Keycode;
use sdl3::pixels::Color;
use sdl3::sys::keycode;
use sdl3::video::Window;
use sdl3::render::Canvas;
use sdl3::rect::Rect;

use std::thread::sleep;
use std::time::{Duration, Instant};
use std::env;
use std::fs::{File, OpenOptions};
use std::io::Read;
use std::io::prelude::*;
use std::process::exit;
use std::thread;

const SCALE: u32 = 4;
const WINDOW_WIDTH: u32 = (SCREEN_WIDTH as u32) * SCALE;
const WINDOW_HEIGHT: u32 = (SCREEN_HEIGHT as u32) * SCALE;
const FPS: f64 = 59.73;

fn main(){
    let builder = thread::Builder::new()
        .name("emulator".into())
        .stack_size(32 * 1024 * 1024);

    let handler = builder.spawn(|| {
        main_thread()
    }).unwrap();

    handler.join().unwrap();
}

fn main_thread() {
    let args: Vec<_> = env::args().collect();
    if args.len() == 1 {
        println!("Usage: cargo run path/to/game");
        return;
    }

    let mut gbd = Debugger::new();
    let mut gb = Cpu::new();
    let filename = &args[1];
    let rom = load_rom(filename);
    gb.load_rom(&rom);
    load_battery_save(&mut gb, filename);
    let title= format!("Emulating: {}", gb.get_title());
    let title = title.as_str();
    
    let sdl_context = sdl3::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();
    let window = video_subsystem.window(title, WINDOW_WIDTH, WINDOW_HEIGHT)
        .position_centered().opengl().build().unwrap();
    let mut canvas = window.into_canvas();
    canvas.clear();
    canvas.present();

    let mut events = sdl_context.event_pump().unwrap();
    let frame_delay = Duration::from_secs_f64(1.0 / FPS);
    let mut next_frame = Instant::now();
    'gameloop: loop {
        for event in events.poll_iter() {
            match event {
                Event::Quit {..} |
                Event::KeyDown { keycode: Some(Keycode::Escape), ..} => {
                    break 'gameloop;
                },
                Event::KeyDown { keycode: Some(Keycode::Space), .. } => {
                    gbd.set_debugging(true);
                },
                Event::KeyDown { keycode: Some(keycode), .. } => {
                    if let Some(button) = key2button(keycode) {
                        gb.press_button(button, true);
                    }
                },
                Event::KeyUp { keycode: Some(keycode), .. } => {
                    if let Some(button) = key2button(keycode) {
                        gb.press_button(button, false);
                    }
                }
                _ => {}
            }
        }

        tick_until_draw(&mut gb, &mut gbd, title);
        let frame = gb.render();
        draw_screen(&frame, &mut canvas);

        let now = Instant::now();
        next_frame += frame_delay;
        if now < next_frame {
            sleep(next_frame - now);
        } else if now - next_frame > Duration::from_millis(100) {
            next_frame = now;
        }
    }
}

fn load_rom(path: &str) -> Vec<u8> {
    let mut buffer: Vec<u8> = Vec::new();

    let mut f = File::open(path).expect("Error opening ROM file");
    f.read_to_end(&mut buffer).expect("Error loading ROM");
    buffer
}

fn draw_screen(data: &[u8], canvas: &mut Canvas<Window>) {
    for i in (0..DISPLAY_BUFFER).step_by(4) {
        canvas.set_draw_color(Color::RGB(data[i], data[i + 1], data[i + 2]));
        let pixel = i / 4;
        let x = (pixel % SCREEN_WIDTH) as u32;
        let y = (pixel / SCREEN_WIDTH) as u32;

        let rect = Rect::new((x * SCALE) as i32, (y * SCALE) as i32, SCALE, SCALE);
        canvas.fill_rect(rect).unwrap();
    }
    canvas.present();
}

fn tick_until_draw(gb: &mut Cpu, gbd: &mut Debugger, gamename: &str) {
    loop {
        let render = gb.tick();
        
        gbd.check_breakpoints(gb.get_pc());
        if gbd.is_debugging() {
            gbd.print_info();
            let quit = gbd.debugloop(gb);
            if quit {
                exit(0);
            }
        }

        if render {
            break;
        }
    }

    if gb.is_battery_dirty() {
        write_battery_save(gb, &gamename);
    }
}

fn key2button(key: Keycode) -> Option<Button> {
    match key {
        Keycode::Down =>    { Some(Button::Down) },
        Keycode::Up =>      { Some(Button::Up) },
        Keycode::Left =>    { Some(Button::Left) },
        Keycode::Right =>   { Some(Button::Right) },
        Keycode::O =>       { Some(Button::Start) },
        Keycode::P =>       { Some(Button::Select) },
        Keycode::X =>       { Some(Button::A) },
        Keycode::Z =>       { Some(Button::B) },
        _ =>                { None },
    }
}

fn write_battery_save(gb: &mut Cpu, gamename: &str) {
    if gb.has_battery() {
        let battery_data = gb.get_battery_data();
        let mut filename = gamename.to_owned();
        filename.push_str(".sav");

        let mut file = OpenOptions::new().write(true).create(true).open(filename).expect("Error opening file");
        file.write(battery_data).unwrap();
        gb.clean_battery();
    }
}

fn load_battery_save(gb: &mut Cpu, gamename: &str) {
    if gb.has_battery() {
        let mut battery_data: Vec<u8> = Vec::new();
        let mut filename = gamename.to_owned();
        filename.push_str(".sav");

        let file = OpenOptions::new().read(true).open(filename);
        if file.is_ok() {
            file.unwrap().read_to_end(&mut battery_data).expect("Error reading save file");
            gb.set_battery_data(&battery_data);
        }
    }
}