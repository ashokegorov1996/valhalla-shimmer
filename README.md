<h1 align="center">Valhalla Shimmer - Ambient Reverb Plugin for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-4c9a2a?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><i>Valhalla Shimmer - ambient reverb plugin, pitch-shifting reverb, Windows VST3, ethereal tails, feedback reverb</i></p>

<p align="center"><img src="./assets/cover.png" alt="Valhalla Shimmer on Windows, reference page banner" width="100%"></p>

<h2 align="center">Windows Install Guide</h2>

<p align="center">
  <a href="https://ashokegorov1996.github.io/valhalla-shimmer/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Valhalla Shimmer

Valhalla Shimmer is an ambient reverb plugin from Valhalla DSP that combines pitch shifting with feedback to produce large, evolving tails. It runs on Windows 10/11 as a VST3 or VST2 plugin inside a compatible DAW host.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | Not required | Not required |
| Storage | 150 MB free | 500 MB free |
| Plugin format | VST3 or VST2 host | 64-bit VST3 host |

## Recipes

### Recipe 1: Load Shimmer on a Send Bus

Route a source through a dedicated reverb send instead of the insert slot.

1. Create a stereo FX return track in your DAW and name it "Shimmer Send".
2. Insert Valhalla Shimmer on that return track as a VST3 plugin.
3. Set the source track's send level to the return at around -12 dB to start.
4. Open the Shimmer window and confirm audio meters move when the source plays.

**Gotcha:** Loading Shimmer as a direct insert on a dry instrument buries the tail under the dry signal; use a send for balance.

### Recipe 2: Build an Ethereal Pad Tail

Turn a short vocal or guitar phrase into a long ambient wash.

1. Set the reverb Mix knob to 100% so only the processed signal passes.
2. Raise Feedback to roughly 0.75 and lengthen Decay to taste.
3. Set Pitch Shift Mode to Single and nudge the shift interval up an octave.
4. Automate the send level in on the phrase and out before the tail rings.
​
**Gotcha:** High feedback with long decay can build up and clip the bus; watch your return meter and trim the send.

### Recipe 3: Save a Custom Preset

Store your ambient settings as a named preset for reuse across projects.

1. Dial in your reverb, pitch, and feedback settings in the Shimmer window.
2. Click the preset menu arrow at the top of the plugin interface.
3. Choose Save Preset and enter a name in the prompt.
4. Confirm the new name appears in the preset list before closing.

**Gotcha:** Presets saved inside a DAW session are host-specific; use the plugin's own Save Preset so they carry between projects.

### Recipe 4: Damp the Metallic Ring

Tame harsh high-frequency build-up on bright source material.

1. Open Shimmer and locate the Damping control.
2. Lower Damping so highs decay faster than lows.
3. Reduce Feedback slightly if the ring persists.
4. A/B bypass to confirm the tail sits behind the source.
​
**Gotcha:** Damping affects the tail only after it enters the reverb; source highs still pass through unless you high-cut before the send.

### Recipe 5: Apply Shimmer to a Drum Room

Add a pitched ambience behind a drum bus without smearing the transients.

1. Insert Shimmer on a parallel drum room return fed from the kit bus.
2. Keep Decay short, around 1.5 to 2.5 seconds.
3. Set Pitch Shift Mode to Dual and use small intervals (fifths, octaves).
4. Blend the return under the dry kit at a low level.

**Gotcha:** Long decay on drums muddies the kick; keep the return high-passed above the kick's fundamental.

### Recipe 6: Freeze a Tail for a Transition
​
Capture a sustained reverb wash that holds through a gap in the arrangement.

1. Route a hit or chord into Shimmer on a send.
2. Crank Feedback near maximum and add Decay during playback.
3. Mute the source so only the frozen tail remains.
4. Pull Feedback back down to release the tail when the next section starts.

**Gotcha:** A near-max feedback setting can self-oscillate; keep a hand on the Feedback knob and monitor output level.

## FAQ

### Does Valhalla Shimmer install as a VST3 or VST2 plugin on Windows?

The Windows installer places both VST3 and VST2 builds in their standard folders, so most DAWs will detect it after a plugin rescan.

### Can I run Shimmer in a 32-bit host on Windows?

No, the current Windows build is 64-bit only. Use a 64-bit DAW to load the plugin.
​
### Where does Shimmer store user presets on Windows?

User presets live in the plugin's Valhalla DSP preset folder under your user documents directory and appear in the preset menu after a restart.

### Does Shimmer support MIDI or tempo sync?

Shimmer is an audio effect with no MIDI input and no tempo-synced parameters; all modulation is handled by the reverb engine itself.

## Notes

Valhalla Shimmer and Valhalla DSP are trademarks of Valhalla DSP, LLC. Windows is a trademark of Microsoft Corporation. This page is an independent reference for the plugin and is not affiliated with or endorsed by Valhalla DSP.

<!-- m:ca7f6af12a -->
