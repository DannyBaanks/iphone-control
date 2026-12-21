# WDA en Linux

```bash
IPHONE_CONTROL_LANG=en iphone-control status | head -n 1
```

```text
State     Ready
```

**Regla de oro.** Antes de reinstalar WDA, comprueba si el servicio ve el iPhone y si la imagen de desarrollador ya está montada. Conserva el certificado que comparten las apps.

## ¿Arranca al iniciar la sesión?

```bash
systemctl --user is-enabled iphone-control.service
```

```text
enabled
```

## ¿Está activo el servicio?

```bash
systemctl --user is-active iphone-control.service
```

```text
active
```

## ¿Qué significa la respuesta?

| Estado | Qué hacer |
|---|---|
| `enabled` | El servicio arrancará al iniciar tu sesión de Linux. |
| `active` | El proceso está en marcha. Comprueba también el estado de WDA. |
| `Starting WDA` | Deja el cable conectado. Si iOS pide habilitar la automatización, confirma en el propio iPhone. |
| `Ready` | Prueba una captura con ISyMCP. |
| `Device is not connected` | Desbloquea el iPhone, desconecta y vuelve a conectar el cable. Comprueba la confianza en la PC. |
| `No matching signing certificate` | La clave local y el certificado del equipo de Apple no coinciden. Revisa la renovación en el firmador que instaló WDA. |

## Problemas frecuentes

- La imagen de desarrollador puede desaparecer al reiniciar el teléfono. Con `IPHONE_CONTROL_PYMOBILEDEVICE3` apuntando al ejecutable, el servicio intenta montarla para el dispositivo seleccionado y comprueba el resultado. La descarga y personalización pueden necesitar internet.
- El perfil de WDA tiene su propio vencimiento. Con `IPHONE_CONTROL_KEEP_CERTIFICATES=1`, si la renovación exige revocar otro certificado, el servicio se detiene en ese paso. Así protege las otras apps firmadas con él.
- Una segunda instancia del servicio que use el mismo socket puede interrumpir el control. Usa la instancia de systemd del usuario.
