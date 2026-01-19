use core::time;
use std::{os::raw::c_void, ptr::null_mut};

use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
        Graphics::Gdi::{
            BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BeginPaint, CreateDIBSection, DIB_RGB_COLORS,
            GetDC, HBITMAP, InvalidateRect, PAINTSTRUCT, RGBQUAD, SRCCOPY, StretchDIBits,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Input::KeyboardAndMouse::{
                VIRTUAL_KEY, VK_A, VK_D, VK_DOWN, VK_LEFT, VK_RIGHT, VK_S, VK_UP, VK_W,
            },
            WindowsAndMessaging::*,
        },
    },
    core::*,
};

use crate::snake::{Direction, SnakeGame};

mod snake;

#[derive(Default)]
struct Framebuffer {
    pub pixels_raw: *mut u8,
    pub bitmap_info: BITMAPINFO,
    pub hbitmap: HBITMAP,
}

static mut FRAMEBUFFER: Framebuffer = Framebuffer {
    pixels_raw: null_mut(),
    hbitmap: HBITMAP(0),
    bitmap_info: BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: 0,
            biHeight: 0,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            biSizeImage: 0,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        },
        bmiColors: [RGBQUAD {
            rgbBlue: 0,
            rgbGreen: 0,
            rgbRed: 0,
            rgbReserved: 0,
        }; 1],
    },
};

static mut INPUT_DIR: Direction = Direction::RIGHT;

fn process_messages() -> bool {
    let mut msg = MSG::default();
    while unsafe { PeekMessageW(&mut msg as *mut MSG, None, 0, 0, PM_REMOVE).as_bool() } {
        match msg.message {
            WM_QUIT => {
                return false;
            }
            _ => unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            },
        }
    }

    return true;
}

fn set_pixel(pixels: &mut [u8], color: (u8, u8, u8), pos: (i32, i32), pitch: i32) {
    let (x, y) = pos;
    let idx = (y * pitch + x * 4) as usize;
    let (r, g, b) = color;
    pixels[idx] = b;
    pixels[idx + 1] = g;
    pixels[idx + 2] = r;
    pixels[idx + 3] = 255;
}

fn draw_game(game: &SnakeGame, pixels: &mut [u8]) {
    for y in 0..game.height() {
        for x in 0..game.width() {
            set_pixel(pixels, (0, 255, 0), (x, y), game.width() * 4);
        }
    }

    for &pos in game.snake_queue() {
        set_pixel(pixels, (128, 0, 128), pos, game.width() * 4);
    }

    set_pixel(pixels, (255, 0, 0), game.fruit_pos(), game.width() * 4);
}

fn game_loop(hwnd: &HWND, game: &mut SnakeGame, pixels: &mut [u8]) {
    loop {
        // Process user input and update game state
        if !process_messages() {
            return;
        }

        game.update(unsafe { INPUT_DIR });

        draw_game(game, pixels);

        unsafe { InvalidateRect(*hwnd, None, false) };

        std::thread::sleep(time::Duration::from_millis(40));
    }
}

fn run_game(hwnd: &HWND) {
    let width = 32;
    let height = 32;
    let mut game = SnakeGame::new(width, height);

    unsafe {
        FRAMEBUFFER.bitmap_info.bmiHeader.biWidth = width;
        FRAMEBUFFER.bitmap_info.bmiHeader.biHeight = height;

        FRAMEBUFFER.hbitmap = CreateDIBSection(
            GetDC(*hwnd),
            &raw const FRAMEBUFFER.bitmap_info,
            DIB_RGB_COLORS,
            &raw mut FRAMEBUFFER.pixels_raw as *mut *mut u8 as *mut *mut c_void,
            None,
            0,
        )
        .expect("Couldn't create bitmap")
    };

    let pixels: &mut [u8] = unsafe {
        std::slice::from_raw_parts_mut(FRAMEBUFFER.pixels_raw, (width * height * 4) as usize)
    };

    game_loop(hwnd, &mut game, pixels);
}

fn main() {
    let h_instance = unsafe { GetModuleHandleW(None).expect("Couldn't get hInstance") };
    let class_name = w!("Snake Game");

    let wc = WNDCLASSW {
        lpszClassName: class_name,
        hInstance: h_instance,
        lpfnWndProc: Some(wndproc),
        ..Default::default()
    };

    unsafe { RegisterClassW(&wc) };

    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class_name,
            class_name,
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            720,
            720,
            None,
            None,
            h_instance,
            None,
        )
    };

    unsafe { ShowWindow(hwnd, SW_SHOWDEFAULT) };

    run_game(&hwnd);
}

extern "system" fn wndproc(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match message {
            WM_KEYDOWN => {
                let keycode = VIRTUAL_KEY(wparam.0 as u16);
                match keycode {
                    VK_UP | VK_W => INPUT_DIR = Direction::UP,
                    VK_DOWN | VK_S => INPUT_DIR = Direction::DOWN,
                    VK_LEFT | VK_A => INPUT_DIR = Direction::LEFT,
                    VK_RIGHT | VK_D => INPUT_DIR = Direction::RIGHT,
                    _ => {}
                }
                LRESULT(0)
            }
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let hdc = BeginPaint(window, &mut ps as *mut PAINTSTRUCT);

                let mut client_rect = RECT::default();
                GetClientRect(window, &mut client_rect as *mut RECT);

                StretchDIBits(
                    hdc,
                    0,
                    0,
                    client_rect.right - client_rect.left,
                    client_rect.bottom - client_rect.top,
                    0,
                    0,
                    FRAMEBUFFER.bitmap_info.bmiHeader.biWidth,
                    FRAMEBUFFER.bitmap_info.bmiHeader.biHeight,
                    Some(FRAMEBUFFER.pixels_raw as *const c_void),
                    &raw const FRAMEBUFFER.bitmap_info,
                    DIB_RGB_COLORS,
                    SRCCOPY,
                );

                LRESULT(0)
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcA(window, message, wparam, lparam),
        }
    }
}
