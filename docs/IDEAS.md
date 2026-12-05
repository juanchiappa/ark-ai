# Registro de Ideas y Decisiones Arquitectónicas (`IDEAS.md`)

Este documento resume las alternativas evaluadas durante el diseño de `ark-ai` y el veredicto técnico adoptado bajo nuestras restricciones innegociables: **0 % red en runtime**, **cero instalación en el host** y **degradación elegante en hardware modesto**.

---

## Tabla de Decisiones y Veredictos

| Componente / Enfoque | Veredicto | Justificación Arquitectónica |
| :--- | :---: | :--- |
| **Rust Workspace (`edition = "2024"`)** | **Aprobado** | Genera binarios nativos estáticos/autocontenidos de mínimo tamaño, arranque en milisegundos, consumo ínfimo de RAM, seguridad de memoria y excelente soporte multiplataforma sin requerir runtimes instalados en el host. |
| **`llama-server` portable (`llama.cpp`)** | **Aprobado** | Ejecutable autónomo altamente optimizado para CPU (AVX2/ARM NEON) y GPUs heterogéneas (Vulkan/CUDA), invocable como subproceso local efímero desde la unidad USB sin dejar rastro en el sistema operativo anfitrión. |
| **SQLite único (`FTS5` + vectores)** | **Aprobado** | Toda la base documental indexada reside en un único archivo `.sqlite` portable. `FTS5` garantiza búsqueda léxica ultrarrápida en milisegundos incluso en equipos con 2 GB de RAM sin LLM (degradación elegante), evitando servidores de bases de datos adicionales. |
| **Kiwix portable (`.zim`)** | **Aprobado** | Estándar probado de alta compresión para distribuir enciclopedias completas (ej. Wikipedia, Wikimed) offline con lectura directa desde medios extraíbles. |
| **Docker / Contenedores** | **Descartado** | Viola la regla de *cero instalación en el host*: exige Docker Desktop o demonios privilegiados (`root`/Admin), virtualización habilitada en BIOS y gigabytes de sobrecarga inaceptables en una PC de emergencia ajena. |
| **Electron / Chromium embebido** | **Descartado** | Añade +150-300 MB de peso base por plataforma y consume cientos de MB de RAM solo para renderizar interfaz, restando memoria vital para la inferencia del modelo o equipos antiguos. Se prefiere binario ligero en Rust + navegador nativo ya presente en el host o TUI/CLI de respaldo. |
| **Ollama daemon** | **Descartado** | Diseñado como servicio residente en segundo plano que escribe en directorios globales del usuario (`~/.ollama`), gestiona descargas de red e instala servicios en el host. Inviable para operación estricta *zero-install* desde USB de solo lectura o cuentas restringidas. |

---

## Ideas en Evaluación para Futuras Versiones (Post `v0.1.0`)

- **Modo de solo lectura física (Write-Protect USB):** Permitir que `launcher`, `SQLite` (`immutable=1`) y `llama-server` operen con el interruptor físico de protección contra escritura activado para inmunidad ante malware en PCs públicas o comprometidas.
- **Interfaz TUI de emergencia en terminal:** Fallback en consola pura para sistemas Linux sin entorno gráfico (servidores rescatados o terminales serie).
- **Perfiles temáticos modulares:** Paquetes curados verificados por `SHA-256` (Salud y Primeros Auxilios, Potabilización y Agricultura, Electrónica y Radioafición).
