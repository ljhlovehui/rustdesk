@echo off
echo 正在检查Git状态...
git status

echo.
echo 添加修改的文件...
git add src/camera_permission.rs
git add src/lib.rs
git add src/server/video_service.rs
git add Cargo.toml

echo.
echo 提交修改...
git commit -F commit_message.txt

echo.
echo 检查远程仓库...
git remote -v

echo.
echo 推送到GitHub...
git push origin main

echo.
echo 创建标签...
git tag -a v1.4.1-camera-enhanced -m "添加摄像头权限管理功能"
git push origin v1.4.1-camera-enhanced

echo.
echo 完成！请访问 https://github.com/ljhlovehui/rustdesk 查看提交结果
pause