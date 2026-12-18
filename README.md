# SQ80 for Maschine+

A CreativeCave port of **[Lichthaus’s mpc-vst-esque80 for MPC](https://github.com/lichthaus/mpc-vst-esque80)**, adapted for the two displays, eight touch-sensitive encoders and screen buttons on standalone Maschine+. Blend three digital oscillators with a resonant low-pass filter, four envelopes and three LFOs. Add your own SQ-80 waves and two program banks independently.

[Install with Chrome](https://photogeen.github.io/creativecave-plugins/installer/?instrument=SQ80) · [Download the SD ZIP](https://github.com/photogeen/maschine-vst-sq80/releases/download/v0.1.0/SQ80-0.1.0-MaschinePlus.zip) · [CreativeCave gallery](https://photogeen.github.io/creativecave-plugins/)

![SQ80 on the Maschine+ displays](screens/preview-1.png)

**6 starters or 80 programs · 13 pages** · No ROM required to start.

## First sounds

Touch encoder **1** for BANK or **2** for PRESET. Turn to scroll. Hold SHIFT for finer control and release to close the overlay. Use the screen buttons for sections. Press a section again to cycle through its pages.

Start with **BASIC**. Open OSC 2, turn WAVE and use LEVEL to blend it with the first oscillator. ENV 2 moves the filter in this sound. There are three oscillator pages, four envelope pages and three LFO pages. The public build uses the six ESQUE80 presets and synthesized waveforms until you add personal data.

![SQ80 second panel page](screens/preview-2.png)
![SQ80 fourth panel page](screens/preview-4.png)

## Installation

**Maschine+ standalone · NativeOS 2.4 · Maschine 3.7.3 · Linux x86-64 VST3**

1. Save your project and back up your card. Enable **Custom VSTs** and **Custom Resources** under **Settings → System → Advanced** and export the built-in resources.
2. Connect the SD card to your computer. In desktop Chrome use the installer above, choose **Native Instruments**, select **SQ80** and include **PANEL**. All private sound files stay on your computer or SD card.
3. Safely eject the card and put it back in Maschine+. Rescan Custom VSTs and reload Custom Resources. Select **Instrument → VST3 → CreativeCave → SQ80** on the first Sound slot. Press button 4 to open PANEL.

For manual setup, extract the release ZIP, merge **Native Instruments** into the SD root and run **Setup.html** with your exported **Built-in/3.7.3**. Keep existing folders. Update shared PANEL to 1.0.3 or later for these controls. [Installation and backup guide](https://github.com/photogeen/creativecave-plugins/blob/main/INSTALL.md)

### Optional SQ-80 files

Choose SQ80 in the [Chrome installer](https://photogeen.github.io/creativecave-plugins/installer/?instrument=SQ80). The following two imports work independently and run locally.

- **Waveforms** — Add a ZIP or individual files containing your own `sq80rom.low` (32 KiB, CRC32 97ecd9a0) and `2202.bin` through `2205.bin` (64 KiB each). Chrome converts the OS wave table and four wave ROMs into `wave0.bin` through `wave3.bin` and `waves.txt`.
- **Sounds** — Add the VSD-2 Toolkit disk dump `vsd-2.gz`, the pair `INTERNALS.bnk` and `ESSNTIAL_1.bnk` (4,080 bytes each), or a combined `presets.pcb` of 80 consecutive 102-byte programs. The two banks replace the six starter slots. Each row shows the six-character name from the selected sound.

Prepared files go under `Native Instruments/VST/SQ80.vst3/Contents/Resources/sq80/`. Keep the library with your projects. Changing banks changes preset positions. Save and restart Maschine+ after adding files. No Ensoniq firmware, factory banks or wave data are distributed here.

Thanks to Rainer Buchty for documenting SQ-80 memory and to [Joakim Eriksson](https://github.com/joakimeriksson/fm1-esq) for the wave and disk references. See [third-party notices](THIRD_PARTY.md) for the oscillator credits.

## PANEL reference

1. PLAY — BANK, PRESET, MASTER, BALANCE, CUTOFF, RESONANCE, KEY TRACK, DCA 4
2. OSC 1 — WAVE, OCTAVE, SEMI, FINE, LEVEL, OSC[0].ENABLE, FM 1, FM 2
3. OSC 2 — WAVE, OCTAVE, SEMI, FINE, LEVEL, OSC[1].ENABLE, FM 1, FM 2
4. OSC 3 — WAVE, OCTAVE, SEMI, FINE, LEVEL, OSC[2].ENABLE, FM 1, FM 2
5. ENV 1 — L1, L2, L3, LV, T1, T2, T3, T4
6. ENV 2 — L1, L2, L3, LV, T1, T2, T3, T4
7. ENV 3 — L1, L2, L3, LV, T1, T2, T3, T4
8. ENV 4 — L1, L2, L3, LV, T1, T2, T3, T4
9. LFO 1 — RATE, WAVE, START, DELAY, END, LFO[0].RESET, LFO[0].HUMAN, MOD SRC
10. LFO 2 — RATE, WAVE, START, DELAY, END, LFO[1].RESET, LFO[1].HUMAN, MOD SRC
11. LFO 3 — RATE, WAVE, START, DELAY, END, LFO[2].RESET, LFO[2].HUMAN, MOD SRC
12. MODE — SYNC, AM, MONO, CYCLE, GLIDE, MOD WHEEL, PITCH, PEDAL
13. FILTER MOD — DEPTH 1, SOURCE 1, DEPTH 2, SOURCE 2, ENVRESTART, OSCRESTART, VOICERESTART, PANIC

[All panel screenshots](screens) · [Browser artwork](screens/overview.png)

## Build and credits

Use Rust with the `x86_64-unknown-linux-gnu` target and Zig 0.14.1 on PATH. Run `sh build.sh` from the repository root. The resulting bundle is under `SD/Native Instruments/VST/`. The Rust dependencies are vendored. The included offline VST3 test host takes the path to the shared object and an optional `--all` flag. The [shared PANEL scripts](https://github.com/photogeen/creativecave-plugins/tree/main/panel) are maintained in the collection repository.

Thanks to **[Lichthaus](https://github.com/lichthaus/mpc-vst-esque80)** for the original instrument and to the Open MPC community. CreativeCave adapted the engine to VST3, mapped the controls and designed the Maschine+ panel and browser images. The [upstream revision](upstream/REVISION) identifies the original source. See [LICENSE](LICENSE) (MIT), [VST3 Rust binding notice](VST3-RS-LICENSE) and [font licence](artwork/OFL.txt). This independent project is unaffiliated with Native Instruments, Akai and the original hardware manufacturers.
