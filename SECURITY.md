# Política de Seguridad (`SECURITY.md`)

## Filosofía de Seguridad en `ark-ai`

`ark-ai` se diseña bajo un modelo de amenaza estricto orientado a medios extraíbles y entornos aislados (*air-gapped*):

1. **Aislamiento de red en runtime:** Los binarios del usuario final solo pueden enlazar sockets en `127.0.0.1` / `::1` cuando levanten servicios locales auxiliares. Cualquier intento de conexión externa se considera una vulnerabilidad crítica.
2. **Integridad de artefactos offline:** Las distribuciones generadas con `usb-builder` verificarán hashes criptográficos `SHA-256` de binarios, modelos `.gguf`, archivos `.zim` y bases `.sqlite` para detectar corrupción o manipulación en tránsito.
3. **Seguridad de información crítica (Anti-Alucinación):** En dominios de emergencia o supervivencia, presentar información inventada como si proviniera de un manual oficial es un riesgo de seguridad física. Todo ajuste que debilite las citas obligatorias `[Archivo.pdf - pág. X]` será tratado como un defecto severo.
4. **Ejecución sin privilegios:** `ark-ai` nunca solicita elevación de privilegios (UAC / `sudo`), reduciendo la superficie de impacto sobre el sistema anfitrión.

---

## Versiones Soportadas

| Versión | Soporte de Seguridad |
| :--- | :---: |
| `0.1.x` (en desarrollo) | Activo |

---

## Reporte de Vulnerabilidades

Si detectás una vulnerabilidad de seguridad (por ejemplo: fugas de red en runtime, escape de rutas fuera del directorio portable, inyección de comandos al invocar plugins o bypass de verificación `SHA-256`):

1. **No abras un Issue público** con detalles explotables.
2. Utilizá la función **Report a vulnerability** (GitHub Private Vulnerability Reporting) del repositorio para notificar de forma privada al mantenedor.
3. Incluí pasos claros de reproducción, sistema operativo afectado e impacto potencial.

Nos comprometemos a acusar recibo del reporte y coordinar la corrección antes de su divulgación pública.
