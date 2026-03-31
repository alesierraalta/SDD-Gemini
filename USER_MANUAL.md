# SDD Gemini Phase Terminal - Manual de Uso e Instalacion

## Descripcion

`sdd-gemini-phase-terminal` es una mini terminal independiente para configurar en que fases del flujo SDD se usa Gemini, con que modelo primario, y con que fallback por capacidad.

Este proyecto esta separado de `SyncSkills`.

El objetivo es mantener intacto el flujo SDD original de OpenCode y usar Gemini CLI directo desde terminal como Step 0 para aprovechar cuota desde la terminal sin romper retrieval, persistence, verification ni formato final de cada fase.

## Requisitos

- Rust instalado (`rustup`, `cargo`)
- OpenCode instalado en el usuario actual
- Estructura global de OpenCode disponible en alguno de estos caminos:
  - `~/.config/opencode/AGENTS.md`
  - `~/.config/opencode/skills/...`
  - `~/.opencode/skills/...`

## Politica de Deteccion

La app trabaja SOLO con configuracion global de OpenCode.

Nunca busca `.opencode` dentro del proyecto actual.
Nunca usa el repo donde la ejecutas para descubrir skills SDD.

La resolucion esta limitada a:
- `~/.config/opencode/AGENTS.md`
- `~/.config/opencode/skills/...`
- `~/.opencode/skills/...`

## Instalacion

Desde la carpeta del proyecto:

```bash
cd "C:\Users\ismar\Downloads\sdd-gemini-phase-terminal"
cargo build
```

Para ejecutarlo:

```bash
cargo run
```

## Estructura del Proyecto

- `Cargo.toml` - manifest del proyecto Rust
- `src/main.rs` - bootstrap de la aplicacion
- `src/config.rs` - persistencia de configuracion propia
- `src/phases.rs` - catalogo de fases SDD
- `src/opencode.rs` - aplica configuracion sobre OpenCode global
- `src/ui.rs` - interfaz TUI
- `README.md` - resumen rapido del proyecto
- `USER_MANUAL.md` - este manual

## Fases SDD Soportadas

- `sdd-init`
- `sdd-explore`
- `sdd-propose`
- `sdd-spec`
- `sdd-design`
- `sdd-tasks`
- `sdd-apply`
- `sdd-verify`
- `sdd-archive`

## Campos Configurables por Fase

Cada fase puede configurar:

- `Enabled` - activa o desactiva Gemini en esa fase
- `Primary model` - modelo principal de Gemini
- `Fallback model` - modelo de fallback ante capacidad agotada
- `Prompt arg` - valor de `-p`, recomendado: `" "`

Al presionar `Enter` sobre `Primary model` o `Fallback model`, la app abre una lista de modelos disponibles. La lista actual usa valores documentados por `@cli_help` de Gemini CLI (`auto`, `pro`, `flash`, `flash-lite`, `gemini-3-pro-preview`, `gemini-3-flash-preview`, `gemini-2.5-pro`, `gemini-2.5-flash`) y conserva `gemini-3.1-pro-preview` como opcion explicita del flujo actual. Si eliges `custom...`, se abre la edicion manual del valor actual.

## Valores por Defecto

- `sdd-explore` habilitada
- `sdd-verify` habilitada
- resto de fases deshabilitadas
- modelo primario: `gemini-3.1-pro-preview`
- fallback: `gemini-3-flash-preview`
- prompt arg: `" "`

## Navegacion y Controles

- `Up/Down` - navegar fases o campos
- `Tab` - cambiar foco entre lista de fases y detalle
- `Enter` - abrir selector, editar un campo o alternar `Enabled`
- `Esc` - cancelar la edicion actual
- `s` - guardar la configuracion propia de la app
- `a` - aplicar la configuracion a OpenCode global
- `A` - copiar la configuracion de la fase actual a todas las fases
- `r` - resetear la fase actual a defaults
- `q` - salir

## Flujo de Uso Recomendado

1. Ejecutar la aplicacion:

```bash
cargo run
```

2. Elegir una fase en la columna izquierda.
3. Editar los campos deseados en la columna derecha.
4. Presionar `s` para guardar la configuracion propia.
5. Presionar `a` para aplicar la configuracion a OpenCode.
6. Probar una fase real de SDD en OpenCode.

## Que Hace la Aplicacion al Aplicar Configuracion

Cuando presionas `a`, la app:

1. Actualiza un bloque gestionado en:

- `~/.config/opencode/AGENTS.md`

2. Inserta, actualiza o elimina bloques gestionados en:

- `~/.config/opencode/skills/<phase>/SKILL.md`
- `~/.opencode/skills/<phase>/SKILL.md`

3. Si una fase esta habilitada, escribe una instruccion Gemini-first para esa fase.
4. Si una fase esta deshabilitada, remueve el bloque gestionado de esa fase.

## Que Pasa Cuando `Enabled = on`

Cuando en una fase pones `Enabled = on`, eso NO instala Gemini ni OpenCode. Lo que hace es marcar esa fase para que, en el siguiente `apply` (`a`), la app escriba el bloque gestionado de integracion en los skills globales.

El proceso real es este:

1. La fase queda activa en la configuracion local de la app.
2. Cuando presionas `s`, esa configuracion se guarda en el archivo propio de la app.
3. Cuando presionas `a`, la app busca el skill global de esa fase.
4. Si encuentra el skill, inserta o actualiza un bloque administrado con estas reglas:
   - usar Gemini primero
   - pasar el prompt completo por `stdin`
   - usar `gemini -m <primary-model> -p " "`
   - si hay `429 RESOURCE_EXHAUSTED` o `MODEL_CAPACITY_EXHAUSTED`, reintentar con `fallback-model`
   - si Gemini sigue fallando, continuar con la fase SDD normal
   - reportar explícitamente que Gemini falló antes del fallback
   - usar la salida de Gemini como draft principal de la fase cuando Step 0 funciona
5. Ese bloque se escribe tanto en:
   - `~/.config/opencode/skills/<phase>/SKILL.md`
   - `~/.opencode/skills/<phase>/SKILL.md`
6. Ademas, se actualiza un bloque gestionado en `~/.config/opencode/AGENTS.md` para dejar documentadas las fases activas y sus modelos.

En resumen:

- `Enabled = on` por si solo no cambia OpenCode todavia
- `Enabled = on` + `s` guarda la decision
- `Enabled = on` + `a` aplica la integracion sobre OpenCode global

## Proceso de Instalacion y Aplicacion Real

Hay dos instalaciones distintas y conviene no mezclarlas:

### 1. Instalacion de la app

Esto instala o compila `sdd-gemini-phase-terminal` como proyecto Rust:

```bash
cd "C:\Users\ismar\Downloads\sdd-gemini-phase-terminal"
cargo build
```

Eso solo prepara la app para correr.

### 2. Aplicacion de la configuracion a OpenCode

Esto ocurre dentro de la app, cuando presionas `a`.

Ese paso no instala paquetes: modifica archivos globales de OpenCode para que ciertas fases SDD queden configuradas con Gemini-first.

O sea:

- `cargo build` / `cargo run` = instalar o ejecutar la app
- `a` dentro de la app = instalar la configuracion sobre OpenCode global

## Estrategia Gemini Configurada

La app aplica este patron:

- handoff seguro por `stdin`
- sin interpolar el prompt completo directamente en shell
- modelo primario configurable
- fallback configurable por capacidad agotada

Patron esperado usando CLI directo en terminal:

```bash
gemini -m <primary-model> -p " "
```

Si hay error de capacidad, retry con:

```bash
gemini -m <fallback-model> -p " "
```

## Archivos Globales Que Modifica

La app modifica archivos del usuario actual, no del repo `SyncSkills`:

- `C:\Users\ismar\.config\opencode\AGENTS.md`
- `C:\Users\ismar\.config\opencode\skills\sdd-init\SKILL.md`
- `C:\Users\ismar\.config\opencode\skills\sdd-explore\SKILL.md`
- `C:\Users\ismar\.config\opencode\skills\sdd-propose\SKILL.md`
- `C:\Users\ismar\.config\opencode\skills\sdd-spec\SKILL.md`
- `C:\Users\ismar\.config\opencode\skills\sdd-design\SKILL.md`
- `C:\Users\ismar\.config\opencode\skills\sdd-tasks\SKILL.md`
- `C:\Users\ismar\.config\opencode\skills\sdd-apply\SKILL.md`
- `C:\Users\ismar\.config\opencode\skills\sdd-verify\SKILL.md`
- `C:\Users\ismar\.config\opencode\skills\sdd-archive\SKILL.md`
- y sus copias espejo en `C:\Users\ismar\.opencode\skills\...`

## Configuracion Propia de la App

La app guarda su configuracion en el directorio de configuracion del sistema usando `ProjectDirs`.

Eso significa que su archivo de config vive fuera del repo y es propio del usuario.

## Limitaciones Actuales

- No importa automaticamente la configuracion ya existente desde OpenCode
- No muestra diff antes de aplicar
- No ejecuta Gemini; solo configura la integracion
- No incluye todavia tests del motor de parcheo

## Verificacion Manual Recomendada

Despues de aplicar la configuracion:

1. Abri `~/.config/opencode/AGENTS.md`
2. Verifica que exista el bloque gestionado por `sdd-gemini-phase-terminal`
3. Abri el `SKILL.md` de una fase habilitada
4. Verifica que exista el bloque `Step 0: Gemini Phase Draft`
5. Corre una prueba real de la fase en OpenCode

## Solucion de Problemas

### La app abre pero no aplica cambios

Verifica que existan estos caminos:

- `C:\Users\ismar\.config\opencode\AGENTS.md`
- `C:\Users\ismar\.config\opencode\skills`

### Una fase no recibe el bloque

La app intenta insertar el bloque antes de `### Step 1:` o despues de `## What to Do`.
Si el skill tiene una estructura muy distinta, puede requerir ajuste en `src/opencode.rs`.

### El modelo configurado no funciona

Eso depende del CLI de Gemini instalado. Los nombres que ya se comprobaron en este entorno fueron:

- `gemini-3.1-pro-preview`
- `gemini-3-flash-preview`

## Resumen

`sdd-gemini-phase-terminal` sirve para administrar de manera visual y separada la integracion Gemini-first por fase SDD, aplicandola sobre OpenCode global sin depender de `SyncSkills`.
