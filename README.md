# YouTube Music Desktop — Rust

Неофициальный клиент для Windows 10/11 x64. Вместо запуска Chrome или Edge программа создаёт нативное окно через winit и встраивает WebView2 через Wry. Интерфейс и медиапотоки предоставляет официальный сайт https://music.youtube.com/.

## Загрузка

После успешной сборки EXE будет доступен в [Releases](https://github.com/vort1xxx/YouTubeMusic-Rust/releases). Журнал автоматической сборки — [Actions](https://github.com/vort1xxx/YouTubeMusic-Rust/actions).

## Сборка

1. Установите Rust (https://rustup.rs/) для Windows с инструментами MSVC. При запросе установите Visual Studio Build Tools с компонентом «Desktop development with C++» и Windows SDK.
2. Если WebView2 Runtime отсутствует, установите Evergreen Runtime с https://developer.microsoft.com/microsoft-edge/webview2/#download-section . Браузер Edge не требуется.
3. Запустите build.bat или выполните cargo build --release --target x86_64-pc-windows-msvc.
4. Готовый файл находится в target/x86_64-pc-windows-msvc/release/YouTubeMusic.exe.

При первой сборке необходим интернет для скачивания зависимостей. Для проигрывания музыки также необходим интернет. После сборки Rust и Visual Studio на компьютере для запуска не нужны, но WebView2 Runtime нужен.

## Архитектура

- src/main.rs — нативное окно, жизненный цикл приложения и обработка ошибок.
- src/engine.rs — встроенный движок WebView2, политика навигации и постоянный локальный профиль.
- Профиль хранится в %LOCALAPPDATA%\YouTubeMusicRust\WebView2. Для очистки закройте приложение и удалите эту папку.
- Переходы верхнего уровня ограничены HTTPS-доменами google.com и youtube.com, всплывающие окна отключены. Внешние ссылки могут быть недоступны. Приложение не подменяет User-Agent и не перехватывает учётные данные.

## Ограничения

Это не новый движок HTML с нуля: WebView2 основан на Chromium и работает как отдельная среда выполнения. В диспетчере задач могут отображаться процессы msedgewebview2.exe. Google может заблокировать вход в аккаунт из WebView; работа подписки Premium и воспроизведения не подтверждена. Не используется обход ограничений Google.

Первоначально компиляция и тесты не выполнялись. Cargo.lock будет создан при первой сборке. Команда для тестов: cargo test --target x86_64-pc-windows-msvc.

## GitHub Releases

Workflow Windows release устанавливает Rust, выполняет тесты, собирает EXE, вычисляет SHA-256 и создаёт релиз с версией из Cargo.toml. Запуск — при первом добавлении workflow в main, при пуше тега v* или вручную через Actions → Windows release → Run workflow. Повторный запуск не перезаписывает существующий релиз. Для новой версии измените version в Cargo.toml и запустите workflow заново.

EXE не подписан. Функциональность Google-авторизации и воспроизведения не проверена.
