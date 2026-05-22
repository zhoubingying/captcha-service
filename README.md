# 校验码微服务接口

## 应用端点

### 生成验证码
- **接口**: `GET /api/captcha/generate`
- **描述**: 生成一个新的验证码图片
- **响应**:
  ```json
  {
    "captcha_id": "uuid",
    "image_base64": "data:image/png;base64,...",
    "expires_in": 300
  }
  ```

### 验证验证码
- **接口**: `GET /api/captcha/verify`
- **参数**:
  - `captcha_id`: 验证码ID
  - `code`: 用户输入的验证码
- **响应**:
  ```json
  {
    "success": true,
    "message": "验证成功"
  }
  ```

### 获取作者信息
- **接口**: `GET /api/captcha/author`
- **响应**:
  ```json
  {
    "success": true,
    "message": "zhoubingying"
  }
  ```

### 健康检查
- **接口**: `GET /health`
- **响应**:
  ```json
  {
    "status": "healthy",
    "service": "captcha-service-in-rust",
    "version": "1.0.0"
  }
  ```

## Dapr 服务端点

### HTTP 调用
- 生成验证码: `GET http://localhost:3500/v1.0/invoke/captcha-service-in-rust/method/api/captcha/generate`
- 验证验证码: `GET http://localhost:3500/v1.0/invoke/captcha-service-in-rust/method/api/captcha/verify`
- 健康检查: `GET http://localhost:3500/v1.0/invoke/captcha-service-in-rust/method/health`

### gRPC 端点
- **地址**: `localhost:50001`

## 服务端口

- **应用端口**: 3000
- **Dapr HTTP 端口**: 3500
- **Dapr gRPC 端口**: 50001
- **指标端口**: 9090

## 启动方式

### 方式一：直接运行（开发环境）

```bash
# 安装依赖
cargo build --release

# 运行服务
cargo run --release

# 或直接运行编译后的二进制文件
./target/release/rust-captcha-service
```

服务将在 `http://localhost:3000` 启动。

### 方式二：Docker 运行

```bash
# 构建 Docker 镜像
sh build-rust.sh

# 运行容器
docker run -d \
  --name rust-captcha-service \
  -p 3000:3000 \
  -e RUST_LOG=info \
  -v $(pwd)/captchas:/app/captchas \
  --restart unless-stopped \
  harbor.icheer.cn/base/captcha-service:ubuntu-24.04

# 查看日志
docker logs -f rust-captcha-service

# 停止容器
docker stop rust-captcha-service
docker rm rust-captcha-service
```

### 方式三：Dapr 独立启动，使用 Docker + Dapr CLI

```bash
# 先启动 Docker 容器
docker run -d \
  --name rust-captcha-service \
  -p 3000:3000 \
  harbor.icheer.cn/base/captcha-service:ubuntu-24.04

# 然后使用 Dapr CLI 附加 sidecar
dapr run \
  --app-id captcha-service-in-rust \
  --app-port 3000 \
  --dapr-http-port 3500 \
  --dapr-grpc-port 50001 \
  --log-level info \
  --app-health-check-path /health
```

### 方式四：使用 Docker Compose + Dapr（完整微服务架构）（推荐）

```bash
# 启动完整的服务网格
docker-compose up -d

# 查看服务状态
docker-compose ps

# 查看日志
docker-compose logs -f captcha-service
docker-compose logs -f dapr-sidecar

# 停止所有服务
docker-compose down

# 停止并删除卷
docker-compose down -v

# 验证服务健康状态
curl http://localhost:3000/health

# 通过 Dapr sidecar 调用服务
curl http://localhost:3500/v1.0/invoke/captcha-service/method/health
```

## 测试验证

### 直接调用应用

```bash
# 健康检查
curl http://localhost:3000/health

# 生成验证码
curl http://localhost:3000/api/captcha/generate

# 验证验证码（替换实际的 captcha_id 和 code）
curl "http://localhost:3000/api/captcha/verify?captcha_id=xxx&code=123456"
```

### 通过 Dapr sidecar 调用

```bash
# 健康检查
curl http://localhost:3500/v1.0/invoke/captcha-service/method/health

# 生成验证码
curl http://localhost:3500/v1.0/invoke/captcha-service/method/api/captcha/generate

# 验证验证码
curl "http://localhost:3500/v1.0/invoke/captcha-service/method/api/captcha/verify?captcha_id=xxx&code=123456"
```

### 通过前端应用调用
#### 启动前端应用
```bash
cd frontend
python app.py
```
#### 访问前端应用
在浏览器中打开 `http://localhost:5000` 即可访问前端应用。

## 环境变量配置

| 变量名 | 默认值 | 描述 |
|--------|--------|------|
| `APP_ENV` | production | 运行环境 |
| `LOG_LEVEL` | info | 日志级别 |
| `RUST_LOG` | info | Rust 日志级别 |
| `CAPTCHA_EXPIRE_SECONDS` | 300 | 验证码过期时间（秒） |
| `CAPTCHA_CACHE_SIZE` | 10000 | 验证码缓存大小 |

## 故障排查

### 端口冲突

如果遇到端口占用问题，可以修改端口映射：

```bash
# 修改 docker-compose.yml 中的端口映射
ports:
  - "3001:3000"  # 将主机端口改为 3001
```

### 容器无法启动

```bash
# 查看容器日志
docker-compose logs captcha-service

# 检查容器状态
docker-compose ps

# 重新构建镜像
docker-compose build --no-cache
docker-compose up -d
```

### Dapr sidecar 连接问题

```bash
# 检查 Dapr sidecar 日志
docker-compose logs dapr-sidecar

# 验证 Dapr 配置
dapr list
```
