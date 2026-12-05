# Regla `00-offline-strict`: Aislamiento de Red y Anti-Alucinación en RAG

Esta regla es de cumplimiento obligatorio para todos los agentes y colaboradores que trabajen en `ark-ai`.

---

## 1. Política Estricta `Offline-First` (Air-Gapped by Design)

`ark-ai` está diseñado para operar en entornos sin conectividad física (emergencias, zonas rurales remotas, cortes de infraestructura o redes aisladas).

### Prohibiciones absolutas en Runtime
- **Cero llamadas externas:** Ningún crate del workspace puede abrir sockets hacia direcciones fuera del loopback local (`127.0.0.1` / `::1`).
- **Cero recursos web remotos:** Las interfaces HTML/CSS/JS servidas localmente no pueden referenciar `https://`, CDNs (`unpkg`, `jsdelivr`, `cdnjs`), Google Fonts, iconos externos ni scripts remotos. Tipografías, estilos e iconos deben viajar embebidos en el binario o dentro del paquete portable.
- **Cero auto-actualizadores o telemetría:** Prohibido verificar nuevas versiones en segundo plano, enviar reportes de fallos o descargar pesos `.gguf` / archivos `.zim` desde el `launcher`. Toda descarga ocurre exclusivamente en fase de preparación mediante herramientas explícitas de build (`usb-builder`) antes del despliegue offline.
- **Rutas relativas portables:** Toda ruta hacia modelos, base SQLite, binarios de `plugins/` y documentos en `biblioteca/` debe resolverse de forma relativa al ejecutable o al directorio raíz del medio USB, nunca mediante rutas absolutas del sistema anfitrión ni claves del Registro de Windows.

---

## 2. Modo Anti-Alucinación Estricto en `rag-engine`

En contextos de supervivencia, primeros auxilios, potabilización de agua, energía o mantenimiento mecánico/eléctrico, **una alucinación del modelo puede poner en riesgo vidas humanas o equipamiento crítico**.

### Reglas obligatorias de generación y respuesta
1. **Anclaje exclusivo en evidencia recuperada:** El LLM solo puede responder utilizando fragmentos recuperados de los manuales verificados almacenados localmente. Tiene prohibido completar vacíos con "conocimiento general" paramétrico del modelo cuando se trate de dosis, proporciones químicas, procedimientos médicos, tensiones eléctricas o pasos de seguridad.
2. **Formato de citación obligatorio:** Toda afirmación factual, paso procedimental o valor numérico entregado por el motor RAG **debe** incluir su cita exacta al documento y página de origen con el formato canónico:
   ```text
   [Archivo.pdf - pág. X]
   ```
   *(Ejemplo: «Hervir el agua de forma continua durante al menos 1 minuto a nivel del mar (3 minutos por encima de 2.000 m) `[OMS_Agua_Emergencias.pdf - pág. 14]`»).*
3. **Declaración explícita de ausencia de datos:** Si un dato crítico solicitado por el usuario **no se encuentra de forma explícita** en los manuales indexados (o si el puntaje de relevancia/evidencia no supera el umbral mínimo), el sistema **debe negarse a inventar o extrapolar** y declarar textualmente que la información no consta en la biblioteca local verificada, ofreciendo aún así acceso directo a los resultados de búsqueda FTS5 más cercanos para inspección humana.
4. **Acceso directo al documento fuente:** Toda cita `[Archivo.pdf - pág. X]` debe permitir al usuario abrir o localizar directamente el archivo original crudo en `biblioteca/` para verificación visual independiente sin depender del LLM.
