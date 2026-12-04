# Voxora 1.5.2 — Smoother audio meters

Download **Voxora-1.5.2-Setup.exe only**. Setup obtains the required files automatically and preserves your settings and models. Close Voxora before updating and select the same installation folder.

## Fixed

- Voxora now opens centered in the available screen area, accounting for the taskbar and Windows display scaling.
- Fixed choppy level bars during the microphone and Discord audio tests: levels are now sampled about 25 times per second through a lightweight path, independently of model checks.
- Smooth frame-based animation with a quick response and a gradual fall. The conversation waveforms use the same animation loop.
- Stale readings fade to zero and sampling pauses when the window is hidden or no audio is active.

## Correction / Français

Correction des barres de niveau audio saccadées lors du test du microphone et du son Discord. Les mesures sont séparées des vérifications des modèles et l'animation des deux canaux est plus fluide. Voxora s’ouvre aussi au centre de l’écran, en tenant compte de la barre des tâches et du zoom Windows. Ces correctifs ont été testés et validés localement.

Includes all 1.5.1 model-selection and interface fixes. Initial downloads require internet; speech recognition and translation run locally after model installation.

The Patch ZIP is an optional manual update for existing installations; it is not a standalone application.
