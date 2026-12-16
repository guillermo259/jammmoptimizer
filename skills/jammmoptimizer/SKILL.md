---
name: jammmoptimizer
description: Optimiza carpetas de imágenes locales con JammmOptimizer. Úsala para comprimir lotes, convertir a WebP, AVIF, JPEG o PNG, generar varios tamaños y medir el ahorro por archivo.
---

# Optimizar imágenes por lotes

Versión en inglés: [SKILL.en.md](SKILL.en.md).

Usa las herramientas MCP de JammmOptimizer si están conectadas a la carpeta del usuario. Si trabajas desde una terminal, usa `jammm` con `--ai`. Consulta `jammm_capabilities` o `jammm --capabilities` si necesitas conocer formatos, parámetros o valores predeterminados.

Identifica la carpeta de entrada y limita el lote a las imágenes solicitadas. El escaneo incluye subcarpetas y omite las carpetas `optimized/` y `originals/` de lotes anteriores, marcadas por JammmOptimizer. Usa `--include-generated` o `includeGenerated: true` solo si el usuario pide reprocesarlas. Usa rutas explícitas. Elige un destino distinto para cada configuración y conserva los originales según la petición. Solo usa `--overwrite` cuando el usuario haya autorizado reemplazar resultados anteriores.

Usa `--file` y `--exclude` para seleccionar, `--estimate --all` para medir cada imagen y `--summary` para totales y errores. Comprueba `targetMet` si hay un peso objetivo. Tras una interrupción usa `--resume` con los mismos ajustes. Usa `--first-frame` solo si el usuario quiere una imagen fija.

Si el usuario pide una simulación o quieres revisar los destinos, usa `jammm_plan` o el siguiente comando adaptado al lote.

```bash
jammm webp ./fotos -o ./web -q 75 --sizes 480,800 --dry-run --ai
```

Si el usuario quiere saber cuánto se ahorraría antes de convertir, usa `jammm_estimate` o `jammm webp ./fotos --estimate --ai`. Es una estimación hecha con una muestra: preséntala como tal cuando `estimate.exact` sea `false`, y menciona `sampleFraction` si es baja. No escribe resultados.

Para ejecutar la conversión, usa `jammm_optimize` o quita `--dry-run`. En MCP los argumentos son un objeto JSON con rutas relativas a la raíz configurada. Por ejemplo, `{"input":"fotos","output":"web","format":"webp","quality":75,"sizes":"480,800"}`. El campo `sizes` es una cadena. Sin ancho base, las escalas usan el ancho de la imagen orientada. Las imágenes pequeñas conservan su ancho máximo.

Para diagnosticar problemas de instalación usa `jammm doctor --ai`; no modifica nada. No ejecutes `jammm update --yes` ni `jammm uninstall --yes` sin que el usuario lo haya pedido. Sin `--yes` solo informan.

Los mensajes salen en español o en inglés según el idioma de la máquina. Si necesitas texto estable, ejecuta con `JAMMM_LANG=en`; las claves del JSON no cambian. La carpeta de resultados predeterminada es `./resultado` en español y `./output` en inglés, así que indica `-o` si el usuario espera una concreta.

Lee el JSON incluso si el proceso termina con código 1. Revisa `error.message` en los errores globales y `results[].error` en fallos individuales. Informa de las imágenes procesadas, variantes, fallos, carpeta final y ahorro medido en `summary.reductionPercent`. Un número negativo significa aumento. En simulación solo se conocen planes y anchos, sin ahorro medido. La calidad del codificador no equivale al porcentaje de pérdida visual. En una conversión larga por MCP puedes pedir progreso con `_meta.progressToken` y cancelarla con `notifications/cancelled`; el servidor no responde a la petición cancelada y los archivos ya escritos permanecen. En MCP puedes enviar `detail: "summary"` para omitir `results` y reducir el tamaño de la respuesta en lotes grandes.
