# Obsi Client 

A lightweight and optimized Roblox launcher, built with Tauri 2 + Rust (backend) and vanilla HTML/CSS/JS (frontend, no framework/build tool).

> Obsi Client is an independent project, not affiliated with Roblox Corporation.

## Features

- **Built-in bootstrapper** — Obsi Client is built with the Rust programming language, making Roblox gameplay smoother and friendlier for low-end PCs/laptops.
- **Per-game performance profiles** — popular game presets (Blox Fruits, Grow a Garden, Brookhaven RP, Adopt Me!, Tower of Hell, DOORS, Pet Simulator 99, Blade Ball, Murder Mystery 2, Jujutsu Shenanigans) + custom games. Games without their own profile follow your global default profile, which GPU detection can auto-lower to Ultra Low Spec on integrated/legacy GPUs. Each game has its own preset: Balanced / Competitive / Ultra Low Spec. All FastFlags must pass a local allowlist validator (17 keys: graphics API, texture/MSAA, grass distance & CSG LOD, DPI/fullscreen) — keys outside the list or outside their value ranges are automatically dropped before the file is written.
- **Target FPS** — change FPS to (60/120/144/240) with targeted replacement that does not touch other XML nodes. The original backup is created automatically once; the Reset button restores it from the backup.
- **OS optimization while playing** — your current power plan is saved, switched to High Performance (or Ultimate Performance if High Performance is not available on the system), then restored when the game stops or the launcher is closed. Launch also starts with a safe cleanup of Roblox log and temporary cache files only.
- **Region selector** — Singapore, Japan, Korea, Australia, India, US West/East, EU West, Brazil, with estimated ping and quality badges. Your choice is saved per game.
- **Cache cleaner** — preview first (size + file count), then delete. Only a safe allowlist: Roblox/strap logs, Roblox/Corestrap Temp folders, strap cache. WebView2 cache and package download folders are marked Caution (deleting means re-download). Game version folders, config, and ClientSettings are never touched.
- **Optimized** — Rust binary + system WebView2, vanilla frontend with no JS dependencies, animations using only `transform`/`opacity`, `backdrop-filter` limited to large panels, release profile with LTO fat + strip.
