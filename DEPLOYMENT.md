# Dapr 部署说明

## 部署方式

### 方式一：使用 Docker Compose（推荐）

1. **构建并启动服务**：
```bash
docker-compose up -d
```

2. **查看服务状态**：
```bash
docker-compose ps
```

3. **查看日志**：
```bash
docker-compose logs -f captcha-service
```

4. **停止服务**：
```bash
docker-compose down
```

### 方式二：使用 Dapr CLI

1. **构建应用**：
```bash
cargo build --release
```

2. **启动 Dapr 运行时**：
```bash
dapr run --app-id captcha-service-in-rust \
          --app-port 3000 \
          --dapr-http-port 3500 \
          --dapr-grpc-port 50001 \
          --config dapr.yaml \
          ./target/release/rust-captcha-service
```

### 方式三：使用 Dapr 多应用运行

1. **构建应用**：
```bash
cargo build --release
```

2. **启动所有应用**：
```bash
dapr run -f dapr.yaml
```

## 服务端点

### 应用端点
- **验证码生成**: `GET http://localhost:3000/api/captcha/generate`
- **验证码验证**: `GET http://localhost:3000/api/captcha/verify`
- **健康检查**: `GET http://localhost:3000/health`

### Dapr 端点
- **HTTP**: `http://localhost:3500/v1.0/invoke/captcha-service-in-rust/method/api/captcha/generate`
- **gRPC**: `localhost:50001`

## 环境变量

| 变量名 | 默认值 | 说明 |
|--------|--------|------|
| APP_ENV | production | 运行环境 |
| LOG_LEVEL | info | 日志级别 |
| RUST_LOG | info | Rust 日志级别 |
| CAPTCHA_EXPIRE_SECONDS | 300 | 验证码过期时间（秒） |
| CAPTCHA_CACHE_SIZE | 10000 | 验证码缓存大小 |

## 健康检查

健康检查端点返回：
```json
{
  "status": "healthy",
  "service": "captcha-service-in-rust",
  "version": "1.0.0"
}
```

## 监控

- **应用端口**: 3000
- **Dapr HTTP 端口**: 3500
- **Dapr gRPC 端口**: 50001
- **指标端口**: 9090

## 故障排除

1. **检查服务是否运行**：
```bash
curl http://localhost:3000/health
```

2. **查看 Dapr 日志**：
```bash
dapr logs --app-id captcha-service-in-rust
```

3. **检查端口占用**：
```bash
netstat -tlnp | grep -E '3000|3500|50001'
```

## 生产环境建议

1. 使用环境变量管理敏感信息
2. 配置持久化存储
3. 启用 TLS 加密
4. 配置资源限制
5. 设置日志轮转
6. 配置监控和告警