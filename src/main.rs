use axum::{
    extract::Query,
    http::StatusCode,
    response::Json,
    routing::get,
    Router,
};

use captcha_rs::Captcha;
use moka::sync::Cache;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tower_http::cors::{Any, CorsLayer};
use uuid::Uuid;
use base64::prelude::*;
use std::fs;
use std::path::Path;
use std::io::Cursor;
use image::{Rgba, DynamicImage};
use rand::Rng;
use imageproc::noise::{gaussian_noise_mut, salt_and_pepper_noise_mut};

// 验证码缓存
type CaptchaCache = Cache<String, String>;

#[derive(Serialize, Deserialize, Debug)]
pub struct CaptchaResponse {
    pub captcha_id: String,
    pub image_base64: String,
    pub expires_in: u64,
}

#[derive(Deserialize, Debug)]
pub struct VerifyCaptchaQuery {
    pub captcha_id: String,
    pub code: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct VerifyResponse {
    pub success: bool,
    pub message: String,
}

#[derive(Serialize)]
struct HealthResponse {
    status: String,
    service: String,
    version: String,
}

async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "healthy".to_string(),
        service: "captcha-service-in-rust".to_string(),
        version: "1.0.0".to_string(),
    })
}

async fn author() -> Json<VerifyResponse> {
    Json(VerifyResponse {
        success: true,
        message: "zhoubingying".to_string(),
    })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    
    let save_dir = "captchas";
    if !Path::new(save_dir).exists() {
        fs::create_dir_all(save_dir)?;
        println!("📁 创建验证码保存目录: {}", save_dir);
    }
    
    println!("🚀 Rust 验证码微服务启动成功！监听：http://0.0.0.0:3000");
    //println!("💾 验证码图片将保存到: {}/", save_dir);

    let cache = CaptchaCache::builder()
        .max_capacity(10000)
        .time_to_live(Duration::from_secs(300))
        .build();

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/api/captcha/generate", get(generate_captcha_color))
        .route("/api/captcha/verify", get(verify_captcha))
        .route("/api/captcha/author", get(author))
        .route("/health", get(health_check))
        .layer(cors)
        .with_state(cache);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}


async fn generate_captcha_color(
    state: axum::extract::State<CaptchaCache>,
) -> Result<Json<CaptchaResponse>, StatusCode> {
    let text_length = 6;
    let width = 320;
    let height = 120;
    let dark_mode = false;
    
    let captcha = Captcha::new(text_length, width, height, dark_mode);
    
    let code = captcha.text.clone();
    let captcha_id = Uuid::new_v4().to_string();
    
    // 解码 base64 图片
    let clean_base64 = captcha.base_img.trim_start_matches("data:image/png;base64,");
    let image_data = BASE64_STANDARD.decode(clean_base64)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let loaded_img = image::load_from_memory(&image_data)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut img = loaded_img.to_rgba8();
    
    gaussian_noise_mut(&mut img, 0.0, 30.0, 42);
    salt_and_pepper_noise_mut(&mut img, 0.05, 42);
    
    let mut buffer = Vec::new();
    let dynamic_img = DynamicImage::ImageRgba8(img);
    dynamic_img.write_to(&mut Cursor::new(&mut buffer), image::ImageFormat::Png)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    let image_base64 = format!("data:image/png;base64,{}", BASE64_STANDARD.encode(&buffer));
    
    // 保存增强后的图片
    // let save_path = format!("captchas/{}.png", captcha_id);
    // if let Err(e) = fs::write(&save_path, &enhanced_image) {
    //     eprintln!("⚠️  保存验证码图片失败: {} - {}", save_path, e);
    // } else {
    //     println!("💾 彩色验证码已保存: {} (代码: {})", save_path, code);
    // }
    
    state.insert(captcha_id.clone(), code.clone());
    
    Ok(Json(CaptchaResponse {
        captcha_id,
        image_base64,
        expires_in: 300,
    }))
}

// 添加彩色噪点和波浪效果
fn add_color_noise_and_waves(image_data: &[u8], width: u32, height: u32) -> Result<Vec<u8>, StatusCode> {
    // 加载图片
    let img = image::load_from_memory(image_data)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut img = img.to_rgba8();
    
    let mut rng = rand::thread_rng();
    
    // 1. 添加彩色噪点
    for _ in 0..500 {  // 噪点数量
        let x = rng.gen_range(0..width);
        let y = rng.gen_range(0..height);
        let pixel = img.get_pixel_mut(x, y);
        
        // 随机彩色噪点
        *pixel = Rgba([
            rng.gen_range(0..=255),  // R
            rng.gen_range(0..=255),  // G
            rng.gen_range(0..=255),  // B
            255,                      // A
        ]);
    }
    
    // 2. 添加彩色波浪效果（在特定位置添加彩色条纹）
    for y in 0..height {
        for x in 0..width {
            // 正弦波效果：在波峰位置添加彩色
            let wave1 = ((y as f32 * 0.1).sin() * 20.0) as i32;
            let wave2 = ((x as f32 * 0.05).cos() * 15.0) as i32;
            
            if (x as i32 - wave1).abs() < 3 || (y as i32 - wave2).abs() < 3 {
                let pixel = img.get_pixel_mut(x, y);
                // 添加半透明彩色效果
                *pixel = Rgba([
                    pixel[0].saturating_add(rng.gen_range(30..100)),
                    pixel[1].saturating_add(rng.gen_range(0..70)),
                    pixel[2].saturating_add(rng.gen_range(0..70)),
                    pixel[3],
                ]);
            }
        }
    }
    
    // 3. 添加彩色随机线条
    for _ in 0..30 {
        let x1 = rng.gen_range(0..width);
        let y1 = rng.gen_range(0..height);
        let x2 = rng.gen_range(0..width);
        let y2 = rng.gen_range(0..height);
        let color = Rgba([
            rng.gen_range(100..255),
            rng.gen_range(0..200),
            rng.gen_range(0..200),
            rng.gen_range(100..200),
        ]);
        
        draw_line(&mut img, x1, y1, x2, y2, color);
    }
    
    // 编码回 PNG
    let mut output = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut output), image::ImageFormat::Png)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(output)
}

// 绘制线条的辅助函数
fn draw_line(img: &mut image::RgbaImage, x1: u32, y1: u32, x2: u32, y2: u32, color: Rgba<u8>) {
    let mut x1 = x1 as i32;
    let mut y1 = y1 as i32;
    let x2 = x2 as i32;
    let y2 = y2 as i32;
    
    let dx = (x2 - x1).abs();
    let dy = (y2 - y1).abs();
    let sx = if x1 < x2 { 1 } else { -1 };
    let sy = if y1 < y2 { 1 } else { -1 };
    let mut err = dx - dy;
    
    loop {
        if x1 >= 0 && x1 < img.width() as i32 && y1 >= 0 && y1 < img.height() as i32 {
            img.put_pixel(x1 as u32, y1 as u32, color);
        }
        
        if x1 == x2 && y1 == y2 { break; }
        
        let e2 = 2 * err;
        if e2 > -dy {
            err -= dy;
            x1 += sx;
        }
        if e2 < dx {
            err += dx;
            y1 += sy;
        }
    }
}

/// 校验验证码
async fn verify_captcha(
    state: axum::extract::State<CaptchaCache>,
    Query(query): Query<VerifyCaptchaQuery>,
) -> Json<VerifyResponse> {
    let captcha_id = query.captcha_id;
    let user_code = query.code.trim().to_lowercase();

    match state.get(&captcha_id) {
        
        Some(correct_code) => {
            if correct_code.to_lowercase() == user_code {
                state.invalidate(&captcha_id);
                
                let save_path = format!("captchas/{}.png", captcha_id);
                if let Err(e) = fs::remove_file(&save_path) {
                    //eprintln!("⚠️  删除验证码图片失败: {} - {}", save_path, e);
                } else {
                    //println!("🗑️  验证码已删除: {}", save_path);
                }

                //println!("验证码正确: {}", user_code);
                
                return Json(VerifyResponse {
                    success: true,
                    message: "验证码正确".to_string(),
                });                

            } else {
                //println!("验证码错误: {}", user_code);
                
                return Json(VerifyResponse {
                    success: false,
                    message: "验证码错误".to_string(),
                });
            }
        }
        None => {
            println!("验证码不存在或已过期: {}", captcha_id);
            
            return Json(VerifyResponse {
                success: false,
                message: "验证码不存在或已过期".to_string(),
            });
        }
    }
}