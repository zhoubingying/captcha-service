# 验证码前端项目使用说明

## 项目结构

```
frontend/
├── app.py              # Flask 应用主文件
└── requirements.txt    # Python 依赖
```

## 安装依赖

```bash
cd frontend
pip install -r requirements.txt
```

## 启动服务

### 1. 先启动 Rust 验证码服务

```bash
cd /home/zhoubingying/captcha-service-in-rust
cargo run
```

验证码服务将运行在 `http://localhost:3000`

### 2. 再启动 Flask 前端服务

```bash
cd /home/zhoubingying/captcha-service-in-rust/frontend
python app.py
```

前端服务将运行在 `http://localhost:5000`

## 访问应用

在浏览器中打开：`http://localhost:5000`

## 功能说明

- **生成验证码**：页面加载时自动生成验证码图片
- **刷新验证码**：点击图片或"刷新验证码"按钮重新生成
- **验证验证码**：输入图片中的字符，点击"验证"按钮
- **验证结果**：显示验证成功或失败的提示信息

## API 端点

### 生成验证码
- **前端路由**：`GET /api/generate-captcha`
- **后端 API**：`GET http://localhost:3000/api/captcha/generate`

### 验证验证码
- **前端路由**：`POST /api/verify-captcha`
- **请求体**：`{"code": "用户输入的验证码"}`
- **后端 API**：`GET http://localhost:3000/api/captcha/verify?captcha_id=xxx&code=xxx`

## 技术栈

- **后端框架**：Flask 3.0.0
- **HTTP 客户端**：requests 2.31.0
- **前端**：原生 HTML/CSS/JavaScript
- **验证码服务**：Rust + Axum