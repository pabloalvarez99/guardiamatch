# Decisiones de arquitectura

## 001 — Monolito modular Rust
Estado: adoptado.
Un único proceso Axum y PostgreSQL. El binario configura el pool, ejecuta migraciones y gestiona apagado. La librería construye el router. Auth y recruitment son módulos separados.
No introducir microservicios durante el piloto: las transacciones y permisos requieren consistencia; escalar procesos no resuelve aún un problema medido.
Próxima separación: DTO/domain/repository por módulo cuando aparezcan segundo caso de uso o pruebas que lo requieran. No crear interfaces vacías.

## 002 — Clientes nativos, contrato común
Estado: Android implementado; iOS planificado.
Kotlin/Android Views y posteriormente Swift/SwiftUI. API HTTP JSON versionada /v1; ninguna regla de autorización reside exclusivamente en la UI.
ApiClient Android no conoce Activities ni conserva credenciales. MainActivity todavía coordina estado/presentación; queda pendiente ViewModel con estado observable y cancelación de tareas por pantalla.
Contrato: ../openapi.json. Los enteros de identidad se tratan como Long/Int64; montos CLP son enteros. Las fechas futuras usarán UTC RFC3339.

## 003 — Identidad y sesiones
Estado: implementado, uso local.
Argon2id para contraseñas con un máximo de cuatro operaciones simultáneas por proceso (429 al saturar); token aleatorio de 256 bits; solo su hash SHA-256 se almacena. Expiración absoluta de siete días. La sesión se consulta en PostgreSQL en cada petición.
Roles actuales: company/guard. Una empresa equivale a una cuenta: NO existe aún organización multiusuario.
Guardias postulan únicamente con su identidad; empresas ven procesos de vacantes propias. Autodeclarar empresa NO implica habilitación legal ni verificación.
Android conserva sesión en memoria. No persistirla en SharedPreferences sin cifrado. Futuro almacenamiento: Keystore Android / Keychain iOS, con revocación.
Antes de Internet: TLS, límites de intentos por identidad/origen, verificación de correo, recuperación segura, protección contra enumeración temporal, pruebas de abuso y proceso de consentimiento.

## 004 — Datos y archivos
Estado: PostgreSQL implementado; archivos planificados.
Migraciones SQL append-only. No editar migraciones aplicadas. Copias y restauraciones deben probarse antes de usuarios reales.
Los documentos futuros irán en almacenamiento privado compatible S3, nunca blobs en tablas ni enlaces públicos. Tabla credentials tendrá propietario, object_key aleatorio, hash, tipo, vencimiento, estado y revisor.
Carga propuesta: autorización -> URL firmada corta -> cuarentena -> validación de tamaño/tipo y malware -> revisión humana -> auditoría. OCR extrae datos, no certifica autenticidad.
Compartir documentos requerirá autorización explícita del guardia y acceso limitado al expediente. No incorporar archivos a logs.

## 005 — Contratación y notificaciones
Estado: planificado.
No confundir postulación con contrato firmado. Futuras transiciones: applied -> interviewing -> documentation -> offered -> accepted -> hired; rejected/withdrawn terminales.
Actualizar mediante versión esperada y transacción, comprobar actor y transición en servidor, registrar audit_event y outbox en la misma transacción.
Worker outbox con reintentos, backoff e idempotencia entregará correo/FCM/APNs. No enviar mensajes desde transacciones HTTP.
La integración con firma o Mi DT requiere un proyecto específico; no está implementada.

## 006 — Operación
Estado: base implementada.
Pool limitado a 10 conexiones, adquisición de 5 segundos, body JSON máximo 16 KiB, /health para vida, /ready para acceso a DB, SIGTERM/SIGINT para drenaje.
BIND_ADDR por defecto 127.0.0.1:8080. Configurar despliegue conscientemente; credenciales locales de Compose no son secretos de producción.
CI compila Android, verifica formato/clippy/tests Rust y ejecuta pruebas contra PostgreSQL efímero.
Pendientes: trazas estructuradas sin PII, métricas, límites HTTP completos, backup/restore, despliegue staging y rollout con migraciones compatibles.

## Prioridades
1. Validación de identidad y recuperación de acceso; endurecer endpoints públicos.
2. Perfil editable con disponibilidad y filtros/paginación del servidor.
3. Organizaciones y membresías antes de múltiples reclutadores.
4. Invitaciones y máquina de estados con auditoría.
5. Documentos privados y autorización de acceso.
6. Outbox y notificaciones; app iOS sobre contrato estabilizado.

## Consultas y crecimiento
Índices por company_id/job_id soportan la consulta de procesos por propietario; sesiones por usuario y vencimiento permiten revocación masiva y limpieza futura. El índice UNIQUE(guard_id,job_id) cubre consultas por guardia.
Los listados usan cursores por id ascendente, 20 filas por defecto y máximo 100. Ciudad y turno se filtran en servidor; disponibilidad se aplica a guardias. Android permite avanzar y volver al inicio. El cursor no promete una instantánea: cambios de disponibilidad pueden alterar resultados entre páginas.
No ejecutar limpieza masiva de sesiones en cada login. Añadir un trabajo periódico con lotes acotados.


## 007 — Perfil y flujo inicial
Estado: implementado.
Perfil propio actualizado junto con identidad básica en una transacción. Datos documentales aún no se verifican.
Transiciones iniciales: Interés confirmado -> Entrevista -> Documentación, rechazo por empresa o retiro por guardia. No se expone estado Contratado.
Control de concurrencia: bloqueo de fila + version esperada. Actualización y evento de auditoría se confirman juntos; la identidad del actor proviene de la sesión, nunca del cuerpo.
GET procesos permanece restringido por propietario. El endpoint de transición devuelve 404 tanto para procesos inexistentes como ajenos.
