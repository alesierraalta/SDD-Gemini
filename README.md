# SDD Gemini Phase Terminal

Mini terminal independiente para configurar en que fases del flujo SDD se usa Gemini, con que modelo primario, y con que fallback por capacidad.

## Objetivo

Esta app NO forma parte de `SyncSkills`.

Su trabajo es:
- guardar una configuracion propia por fase SDD,
- editar los archivos globales de OpenCode,
- y aplicar una estrategia Gemini-first por fase usando handoff seguro por `stdin`.

La idea NO es reemplazar SDD por otro workflow. La idea es mantener el mismo flujo SDD y usar Gemini CLI directo desde terminal como Step 0 para consumir cuota desde la terminal mientras se preservan las reglas originales de cada fase.

Regla operativa:
- `Enabled = on` -> Gemini primero para esa fase, y si falla, fallback a SDD normal con aviso explícito.
- `Enabled = off` -> SDD normal, sin Gemini.

## Alcance de Deteccion

La app trabaja SOLO contra roots globales de OpenCode del usuario actual.

No busca ni intenta detectar `.opencode` dentro del proyecto actual.
No inspecciona el repositorio donde fue ejecutada para resolver skills SDD.

Los targets soportados son exclusivamente:
- `~/.config/opencode/AGENTS.md`
- `~/.config/opencode/skills/...`
- `~/.opencode/skills/...`

## Fases soportadas

- `sdd-init`
- `sdd-explore`
- `sdd-propose`
- `sdd-spec`
- `sdd-design`
- `sdd-tasks`
- `sdd-apply`
- `sdd-verify`
- `sdd-archive`

## Comportamiento de aplicacion

Para cada fase habilitada, la app inserta un bloque administrado en el skill global correspondiente en:

- `~/.config/opencode/skills/<phase>/SKILL.md`
- `~/.opencode/skills/<phase>/SKILL.md`

Tambien mantiene un bloque global administrado en:

- `~/.config/opencode/AGENTS.md`

## Controles

- `Up/Down`: navegar fases o campos
- `Tab`: cambiar foco
- `Enter`: abrir selector, editar o alternar
- `Esc`: cancelar edicion
- `s`: guardar config propia
- `a`: aplicar config a OpenCode
- `A`: copiar config de la fase actual a todas las fases
- `r`: resetear fase actual a defaults
- `q`: salir

## Notas

- La app documenta el patron seguro para CLI directo: `stdin` + `gemini -m <model> -p " "`
- El selector de modelos mezcla aliases/model IDs documentados por `@cli_help` de Gemini CLI con `gemini-3.1-pro-preview`, que se mantiene como opcion explicita del flujo actual
- El objetivo es ejecutar Gemini directamente desde terminal; no usar wrappers Python para el flujo normal
- La app no compila ni ejecuta Gemini por si sola; solo configura la integracion global
- Si un skill no tiene una estructura esperada, la app intenta insertar el bloque antes de `### Step 1:` o al final de `## What to Do`
