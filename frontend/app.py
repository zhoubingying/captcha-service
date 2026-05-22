from flask import Flask, render_template_string, request, jsonify, session
import requests
import os
import base64

app = Flask(__name__)
app.secret_key = os.urandom(24)

CAPTCHA_API_URL = "http://localhost:3000"
CAPTCHA_API_URL_DAPR = "http://localhost:3500/v1.0/invoke/captcha-service-in-rust/method/api/captcha/generate"

HTML_TEMPLATE = """
<!DOCTYPE html>
<html lang="zh-CN">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>验证码示例</title>
    <style>
        * {
            margin: 0;
            padding: 0;
            box-sizing: border-box;
        }
        body {
            font-family: 'Arial', sans-serif;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            min-height: 100vh;
            display: flex;
            justify-content: center;
            align-items: center;
            padding: 20px;
        }
        .container {
            background: white;
            border-radius: 20px;
            padding: 40px;
            box-shadow: 0 20px 60px rgba(0, 0, 0, 0.3);
            max-width: 400px;
            width: 100%;
        }
        h1 {
            text-align: center;
            color: #333;
            margin-bottom: 30px;
            font-size: 24px;
        }
        .captcha-container {
            text-align: center;
            margin-bottom: 20px;
        }
        .captcha-image {
            border: 2px solid #ddd;
            border-radius: 10px;
            margin-bottom: 15px;
            cursor: pointer;
            transition: transform 0.3s ease;
        }
        .captcha-image:hover {
            transform: scale(1.02);
        }
        .refresh-btn {
            background: #667eea;
            color: white;
            border: none;
            padding: 8px 16px;
            border-radius: 5px;
            cursor: pointer;
            font-size: 14px;
            transition: background 0.3s ease;
        }
        .refresh-btn:hover {
            background: #5568d3;
        }
        .form-group {
            margin-bottom: 20px;
        }
        label {
            display: block;
            margin-bottom: 8px;
            color: #555;
            font-weight: 500;
        }
        input[type="text"] {
            width: 100%;
            padding: 12px;
            border: 2px solid #ddd;
            border-radius: 8px;
            font-size: 16px;
            transition: border-color 0.3s ease;
        }
        input[type="text"]:focus {
            outline: none;
            border-color: #667eea;
        }
        .submit-btn {
            width: 100%;
            padding: 14px;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: white;
            border: none;
            border-radius: 8px;
            font-size: 16px;
            font-weight: 600;
            cursor: pointer;
            transition: transform 0.3s ease, box-shadow 0.3s ease;
        }
        .submit-btn:hover {
            transform: translateY(-2px);
            box-shadow: 0 5px 20px rgba(102, 126, 234, 0.4);
        }
        .message {
            margin-top: 20px;
            padding: 12px;
            border-radius: 8px;
            text-align: center;
            font-weight: 500;
            display: none;
        }
        .message.success {
            background: #d4edda;
            color: #155724;
            border: 1px solid #c3e6cb;
            display: block;
        }
        .message.error {
            background: #f8d7da;
            color: #721c24;
            border: 1px solid #f5c6cb;
            display: block;
        }
        .loading {
            text-align: center;
            color: #999;
            font-style: italic;
        }
    </style>
</head>
<body>
    <div class="container">
        <h1>验证码验证</h1>
        
        <div class="captcha-container">
            <img id="captchaImage" class="captcha-image" src="" alt="验证码" onclick="refreshCaptcha()">
            <br>
            <button class="refresh-btn" onclick="refreshCaptcha()">刷新验证码</button>
        </div>
        
        <form id="captchaForm" onsubmit="verifyCaptcha(event)">
            <div class="form-group">
                <label for="captchaCode">请输入验证码：</label>
                <input type="text" id="captchaCode" name="captchaCode" 
                       placeholder="输入图片中的字符" required autocomplete="off">
            </div>
            <button type="submit" class="submit-btn">验证</button>
        </form>
        
        <div id="message" class="message"></div>
    </div>

    <script>
        let currentCaptchaId = '';

        function refreshCaptcha() {
            const img = document.getElementById('captchaImage');
            const messageDiv = document.getElementById('message');
            const codeInput = document.getElementById('captchaCode');
            
            messageDiv.className = 'message';
            messageDiv.style.display = 'none';
            codeInput.value = '';
            
            img.src = '/api/generate-captcha?' + new Date().getTime();
        }

        function verifyCaptcha(event) {
            event.preventDefault();
            
            const code = document.getElementById('captchaCode').value;
            const messageDiv = document.getElementById('message');
            
            fetch('/api/verify-captcha', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify({ code: code })
            })
            .then(response => response.json())
            .then(data => {
                if (data.success) {
                    messageDiv.className = 'message success';
                    messageDiv.textContent = '✓ ' + data.message;
                    messageDiv.style.display = 'block';
                    
                    setTimeout(() => {
                        refreshCaptcha();
                    }, 2000);
                } else {
                    messageDiv.className = 'message error';
                    messageDiv.textContent = '✗ ' + data.message;
                    messageDiv.style.display = 'block';
                }
            })
            .catch(error => {
                messageDiv.className = 'message error';
                messageDiv.textContent = '验证失败，请重试';
                messageDiv.style.display = 'block';
                console.error('Error:', error);
            });
        }

        window.onload = function() {
            refreshCaptcha();
        };
    </script>
</body>
</html>
"""

@app.route('/')
def index():
    return render_template_string(HTML_TEMPLATE)

@app.route('/api/generate-captcha')
def generate_captcha():
    try:
        # response = requests.get(f"{CAPTCHA_API_URL}/api/captcha/generate")        
        response = requests.get(f"{CAPTCHA_API_URL_DAPR}")
        response.raise_for_status()
        data = response.json()
        
        session['captcha_id'] = data['captcha_id']
        
        image_base64 = data['image_base64']
        if image_base64.startswith('data:image/png;base64,'):
            image_base64 = image_base64.split(',')[1]
        
        image_data = base64.b64decode(image_base64)
        
        return image_data, 200, {'Content-Type': 'image/png'}
    except requests.exceptions.RequestException as e:
        return jsonify({'error': '无法连接到验证码服务'}), 500

@app.route('/api/verify-captcha', methods=['POST'])
def verify_captcha():
    try:
        data = request.get_json()
        user_code = data.get('code', '')
        captcha_id = session.get('captcha_id')
        
        if not captcha_id:
            return jsonify({'success': False, 'message': '请先生成验证码'}), 400
        
        response = requests.get(
            f"{CAPTCHA_API_URL}/api/captcha/verify",
            params={
                'captcha_id': captcha_id,
                'code': user_code
            }
        )
        response.raise_for_status()
        result = response.json()
        
        if result['success']:
            session.pop('captcha_id', None)
        
        return jsonify(result)
    except requests.exceptions.RequestException as e:
        return jsonify({'success': False, 'message': '验证失败，请重试'}), 500

if __name__ == '__main__':
    print("🚀 Flask 前端服务启动成功！访问：http://localhost:5000")
    print("📝 确保验证码服务已启动：http://localhost:3000")
    app.run(host='0.0.0.0', port=5000, debug=True)