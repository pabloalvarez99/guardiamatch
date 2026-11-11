# GuardiaMatch
Primera iteración Android nativa en Kotlin + API Rust/Axum + PostgreSQL.
Repositorio independiente del prototipo web.

## Alcance
- Android: lista y filtro de guardias, perfil, vacantes, publicación y postulación con cuenta autenticada, consulta de procesos.
- Rust: API JSON versionada, validación de entradas, migraciones automáticas y persistencia PostgreSQL.
- Desarrollo local con registro, login y roles empresa/guardia. Contraseñas con Argon2id y sesiones aleatorias con hash SHA-256 en PostgreSQL, expiración de siete días y revocación al salir. Android conserva el token solo en memoria del proceso: rotar la pantalla mantiene la sesión; cerrar el proceso exige iniciar sesión nuevamente. No exponer a Internet hasta implementar HTTPS, límites de intentos y verificación de correo.
- Pendientes: verificación de correo, recuperación de contraseña, invitaciones, revisión documental, estados de contratación, notificaciones, pruebas instrumentadas y aplicación iOS.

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
- POST /v1/applications: {"job_id":1}
Postulaciones duplicadas: 409. Referencias inexistentes o vacantes inválidas: 400.

## iOS
La futura app será Swift/SwiftUI y consumirá la misma API HTTP JSON.
No se ha implementado iOS en esta entrega. Base de datos y reglas del servidor serán compartidas; interfaz y almacenamiento de credenciales serán nativos en cada plataforma.

## Autenticación
POST /v1/auth/register: email, password (12–128 bytes), role (company/guard), name, city.
POST /v1/auth/login: email, password.
Ambos devuelven token, role y user_id. Enviar Authorization: Bearer TOKEN en todas las rutas /v1 salvo registro y login.
POST /v1/auth/logout revoca la sesión actual.
Solo empresas publican; solo guardias postulan. El servidor obtiene la identidad desde la sesión.
Los procesos se filtran por guardia postulante o empresa propietaria de la vacante.
Las filas demo antiguas quedan sin propietario; no son cuentas para iniciar sesión.

## Verificación
`cargo test --manifest-path backend/Cargo.toml`
Con la API activa: `python scripts/smoke.py`.
El smoke crea cuentas/vacantes de prueba y valida aislamiento, permisos, duplicados y cierre de sesión.
APK compilado; pendiente prueba en emulador/dispositivo.

## Arquitectura y CI
- [Decisiones y evolución](docs/architecture/decisions.md).
- [Contrato OpenAPI](docs/openapi.json), compatible con clientes Android/iOS.
- Servidor: main configura recursos; lib construye rutas; auth/recruitment separan responsabilidades.
- Android: ApiClient centraliza transporte y errores sin retener Activity ni credenciales.
- /health comprueba vida; /ready comprueba DB. BIND_ADDR opcional; por defecto solo loopback.
- Límite JSON 16 KiB y máximo cuatro tareas Argon2 simultáneas por proceso. Esto NO sustituye límites por usuario/IP.
- GitHub Actions compila APK y ejecuta formato, clippy, pruebas Rust e integración PostgreSQL.


## Perfil, búsqueda y seguimiento
- GET/POST /v1/profile: el guardia lee/edita solo su perfil; campos desconocidos rechazados.
- GET /v1/guards y /v1/jobs: city (subcadena literal), shift, after y limit (1–100, por defecto 20). Guardias también available=true/false.
- GET /v1/applications: after y limit; siempre restringido a participantes.
- Orden ascendente por id; usar el último id como after para continuar.
- POST /v1/applications/{id}/status: status y version esperada. Empresas avanzan a Entrevista/Documentación o Rechazada; guardias pueden retirar. Estados terminales no se reabren.
- Cada transición se bloquea y audita en la misma transacción. Una versión antigua devuelve 409.
- Este flujo no certifica contratación ni firma de contratos.
