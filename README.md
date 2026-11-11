# GuardiaMatch
Primera iteración Android nativa en Kotlin + API Rust/Axum + PostgreSQL.
Repositorio independiente del prototipo web.

## Alcance
- Android: lista y filtro de guardias, perfil, vacantes, publicación y postulación con identidad demo, consulta de procesos.
- Rust: API JSON versionada, validación de entradas, migraciones automáticas y persistencia PostgreSQL.
- Solo desarrollo local: no hay autenticación ni autorización; las identidades son ficticias y seleccionables. No exponer la API a Internet.
- Pendientes: registro/login y roles, invitaciones, revisión documental, estados de contratación, notificaciones, pruebas instrumentadas y aplicación iOS.

## Ejecutar backend
Requisitos: Rust estable, Docker Compose.
```sh
docker compose up -d
export DATABASE_URL=postgres://guardiamatch:local-development-only@127.0.0.1:55432/guardiamatch
cargo run --manifest-path backend/Cargo.toml
```
API escucha en 127.0.0.1:8080. Las migraciones crean datos ficticios una sola vez.
El volumen Docker conserva los datos entre reinicios.

## Android
Abrir android/ en Android Studio. JDK 17 o 21, Android SDK 36.
```sh
cd android
./gradlew assembleDebug
```
APK: android/app/build/outputs/apk/debug/app-debug.apk.
El emulador conecta a http://10.0.2.2:8080.
Para dispositivo USB: ejecutar `adb reverse tcp:8080 tcp:8080` y configurar la URL de la app a http://127.0.0.1:8080.
HTTP sin TLS habilitado solo en debug; release requiere HTTPS.
No hay WebView ni framework híbrido: interfaz Android Views escrita en Kotlin.

## API v1
- GET /health
- GET /v1/guards
- GET /v1/jobs
- POST /v1/jobs: {"title":"Guardia","city":"Calama","shift":"Día","salary":800000}
- GET /v1/applications
- POST /v1/applications: {"guard_id":1,"job_id":1}
Postulaciones duplicadas: 409. Referencias inexistentes o vacantes inválidas: 400.

## iOS
La futura app será Swift/SwiftUI y consumirá la misma API HTTP JSON.
No se ha implementado iOS en esta entrega. Base de datos y reglas del servidor serán compartidas; interfaz y almacenamiento de credenciales serán nativos en cada plataforma.
