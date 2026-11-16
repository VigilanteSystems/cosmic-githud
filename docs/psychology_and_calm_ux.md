# Cognitive Psychology and Calm UX Design for Ambient Developer HUDs

This document details the cognitive psychology, perceptual neuroscience, and human-computer interaction (HCI) foundations governing `cosmic-applet-git-hud`.

---

## 1. Calm Technology Foundations (Weiser, Brown & Case)

Modern desktop workflows suffer from attentional fragmentation: continuous push notifications, red alert badges, unprompted modal alerts, and high-frequency context switching.

In *The Coming Age of Calm Technology* (Mark Weiser and John Seely Brown, Xerox PARC, 1996) and subsequent expansions by Amber Case:
* **The Periphery Principle**: The human attention system operates across two discrete attentional zones:
  1. *Focal Attention*: High metabolic cost, single-threaded, easily fatigued, required for deep analytical tasks (code authoring, debugging).
  2. *Peripheral Awareness*: Low metabolic cost, parallel, continuous, non-interruptive.
* **Seamless Attentional Transit**: Calm systems inhabit the periphery by default. They smoothly transition into the focal field only when relevant change occurs (such as an AI agent landing a commit), then quietly recede without demanding active dismissal or user interaction.

`cosmic-applet-git-hud` embodies this principle: it does not demand focus. It functions like an ambient weather dial on the desktop perimeter.

---

## 2. Cognitive Load Theory & Flow State Preservation (Sweller, 1988)

* **Cost of Interruption**: Empirical research in software engineering ergonomics shows that recovering from an intrusive interruption (dialog box, notification sound, task switch) requires an average of 15 to 23 minutes to rebuild working memory schemas.
* **Extraneous Cognitive Load**: Displaying full commit graphs, file trees, and SHA-256 hashes constantly on screen imposes unnecessary visual clutter and visual search overhead.
* **The "Git Weather" Paradigm**: Developers do not need a secondary Git client on their desktop wallpaper. What they need is ambient reassurance:
  * Are agents or background jobs actively committing right now?
  * What was the last discrete unit of work completed?
  * Has the tree been quiet or dirty?
* By limiting glanceable content to repo identity, agent badge, and single-line summary, extraneous cognitive load drops to near zero.

---

## 3. Visual Ergonomics & Preattentive Processing (Treisman, 1985)

According to Anne Treisman's *Feature Integration Theory*, low-level visual features are extracted automatically in parallel by the human visual cortex before focal attention is deployed (< 200 ms):

### A. Motion & Peripheral Sensitivity
* Peripheral vision is heavily rod-dominated, making it hyper-sensitive to abrupt visual transients, flicker, and high-frequency motion.
* **Anti-Pattern**: Harsh blinking, flashing animations, or high-contrast strobe effects trigger primal orienting reflexes, forcing an involuntary saccade and ripping the developer out of flow.
* **Calm Pattern**: A slow, ease-out vertical displacement (10–14 pixels over 800ms) with a gentle alpha fade-in. This registers as smooth natural motion without triggering alert reflexes.

### B. Chromatic Psychology
* **Avoid False Urgency**: Red and bright neon orange are hardcoded in human psychology and modern UI convention as alarms (build failure, conflict, error).
* **Calm Palette**:
  * Agent Activity / New Commit: Soft Teal / Cyan (`#29b6f6` / `#26a69a`). Communicates progress, vitality, and safety.
  * Dirty Uncommitted State: Gentle warm amber (`#ffa726`), not harsh red.
  * Resting / Idle: Monochromatic low-luminance slate fading toward ~32% floor opacity over the age horizon.

---

## 4. Glanceability Metrics (< 500ms Comprehension)

Inspired by smartwatch complications and aerospace HUD design:
* **Target Fixation Time**: Less than 500 milliseconds.
* **Visual Hierarchy**:
  1. **Primary Anchor**: Repository identifier chip.
  2. **Actor Tag**: Compact agent/author badge (e.g., `[Claude]`, `[Antigravity]`, `[Dev]`).
  3. **Event Summary**: First 32–36 characters of commit subject line.
  4. **Temporal Recency**: Relative time label (`now`, `4m`, `18m`).

---

## 5. Microinteraction Architecture: The Activity Bubbler

When an event is detected by the filesystem watcher (`notify`):
1. **Looming / Birth Phase (0 - 400ms)**:
   * Event badge scales gently from 0.95 to 1.0.
   * Opacity ramps from 0.0 to 1.0.
   * Displacement translates upward 12 pixels.
2. **Persistence Phase (0s - 10s after activity)**:
   * Information stays fully legible at 100% strength for 10 seconds.
   * Allows the developer to glance whenever their eyes reach a natural code break.
3. **Decay Phase (after 10s)**:
   * Backdrop and text fade together with a smoothstep curve from 1.0 down to ~0.32.
   * The horizon is 30 minutes by default, or the configured repository display lifetime if shorter (clamped to 60s..30min).
   * Age remains visible without a sudden step; the row retires entirely only when the TTL is reached.

---

## 6. Delegation Architecture (Fitts's Law & Tool Specialization)

* **Separation of Concerns**: Git client ecosystems already possess world-class dedicated applications for interactive staging, hunk review, rebasing, and branch navigation (GitKraken, GitHub Desktop, Sublime Merge, Lazygit, Gitg).
* **Fitts's Law**: Moving a cursor to inspect or interact with an ambient element should provide direct, frictionless activation.
* **Single-Click Dispatch**: Clicking an ambient repo pill or commit bubble launches the developer's pre-configured external Git client directly anchored to that repository path, avoiding duplicative bloat inside the applet.

---

## 7. Backdrop Transparency & Quiet Retirement (TTL)

### A. Translucency as Peripheral Integration
Opaque cards behave like windows pasted over the wallpaper: high figure-ground contrast, permanent visual weight, and a constant low-grade demand for attention. A translucent backdrop instead borrows the wallpaper's luminance and hue, so the HUD reads as part of the desktop rather than a floating alert.

* **Glassmorphism without blur**: Wayland layer surfaces do not expose a portable backdrop-blur primitive. GitHUD simulates glass with a translucent tint plus a hairline 8%-alpha border and an 8px radius. The border is essential at low opacity: it preserves figure-ground separation without raising overall contrast.
* **Opacity as a calm dial**: Exposing transparency directly lets users tune the HUD to their wallpaper. Busy wallpapers want higher opacity for legibility; flat wallpapers want lower opacity for seamlessness.
* **Preset anchoring**: Named presets (Glass Dark, Slate, Midnight, etc.) reduce decision fatigue. The opacity slider then fine-tunes one perceptual dimension instead of asking users to author a color from scratch.

### B. Quiet Retirement: Repo TTL as Semantic Decay
Stale repository rows are a form of ambient clutter. A repo last touched two weeks ago carries no situational value and silently taxes peripheral attention every time the wallpaper is visible.

* **Decay before removal**: The row has already faded toward the ~32% floor before the TTL expires (or reaches it at the floor when horizon equals TTL). Removal therefore reads as the end of an already-quiet element, not a sudden disappearance.
* **No alert semantics**: TTL never produces a toast, a blink, or a sound. The row simply stops being rendered on a later frame. This preserves the calm-computing contract: information enters and leaves the periphery without demanding focal attention.
* **Global, predictable policy**: One global lifetime (Off / 1h / 6h / 12h / 24h / 48h / 7d) keeps the rule legible. Per-repo exceptions would add configuration surface and make the HUD harder to predict.
* **Restart-safe recency**: Activity is stored as wall-clock unix seconds seeded from the head commit timestamp. TTL therefore remains correct after a daemon restart, including immediately after a reboot when a monotonic clock has too little history.
