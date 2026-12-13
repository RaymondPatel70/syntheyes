<h1 align="center">Syntheyes - Camera Tracking and Matchmoving Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-3178c6?style=flat" alt="Release 2026"></p>

<p align="center"><i>Syntheyes - camera tracking, matchmoving, 3D tracking, VFX tracking</i></p>

<p align="center"><img src="./assets/cover.png" alt="Syntheyes on Windows, reference page banner" width="100%"></p>

<h2 align="center">Deploy on Windows 10/11</h2>

<p align="center">
  <a href="https://raymondpatel70.github.io/syntheyes/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Syntheyes

Syntheyes is a 3D tracking and matchmove application from Boris FX, formerly Andersson Technologies. It reconstructs camera motion and scene geometry from footage so live-action plates can be combined with CG elements in visual effects work.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Quad-core x86-64 | 8-core or higher |
| RAM | 8 GB | 32 GB |
| GPU | OpenGL 3.3 capable | Discrete GPU with 4 GB VRAM |
| Storage | 2 GB free space | SSD with 10 GB free for caches |
| Footage | 1080p image sequence | 4K or higher, EXR or DPX sequences |

## Recipes
​
### Recipe 1: Track a moving shot and solve the camera

Recover camera motion from a handheld plate so CG can be added later.

1. Choose File, then Import and select the image sequence for your shot.
2. In the Automatic Tracking panel, set the frame range and click Track All.
3. Open the Solver panel and click Solve, watching the solve error readout.
4. Use the 3D viewport to check that track points sit correctly on scene geometry.

**Gotcha:** Poorly masked foreground objects get tracked as background and inflate solve error, so mask them before re-solving.

### Recipe 2: Export a solved camera to After Effects

Send a solved camera and survey points to a compositor as an .ma or JSX file.
​
1. Solve the shot, then open File, then Export.
2. Choose After Effects Camera from the export format list.
3. Set the export frame range and units, then pick the output folder.
4. Click Export and load the generated script in After Effects.

**Gotcha:** Export scales in the wrong unit system break parallax, so confirm the scene scale matches your composite setup.

### Recipe 3: Set up a coordinate system with survey points

Align a solved scene to real-world coordinates using known marker positions.

1. Create empty objects at your known survey positions using the Create menu.
2. In the Solver panel, assign each empty to its tracked point as a constraint.
3. Enable the constraint checkboxes and click Solve again.
4. Verify axis directions and origin in the 3D viewport against your survey data.

**Gotcha:** One bad survey point drags the whole solve, so test with constraints enabled one at a time.

### Recipe 4: Track an object with a moving mesh

Attach a moving object to a 3D mesh so it can be replaced or extended.
​
1. Import the mesh with File, then Import, and align it roughly to the object.
2. Open the Mesh Tracking panel and enable tracking on the mesh surface.
3. Track across the shot, pausing to correct drift on keyframes.
4. Bake the resulting transforms for the object and export them.

**Gotcha:** Textured, reflective surfaces track poorly without added markers, so add temporary tracking markers to the set if possible.

### Recipe 5: Stabilize a shot with tracked points

Remove camera shake for a locked-off look in the final composite.

1. Track several steady background features in the Automatic Tracking panel.
2. Go to the Stabilize section and select four tracked points.
3. Set the reference frame and click Stabilize to generate the offset.
4. Export the stabilized sequence as an image sequence.

**Gotcha:** Stabilizing crops the frame edges, so track points spread wide and check that no tracked area leaves the frame.

### Recipe 6: Export a tracking data file to Maya or Blender
​
Hand off camera and track point data to a 3D package for layout.

1. Open File, then Export and choose Maya or Blender from the format list.
2. Select camera, tracked points, and any solved meshes for export.
3. Set the frame rate and export units, then choose the destination folder.
4. Import the file in the target application and confirm frame timing matches.

**Gotcha:** Frame rate mismatches between Syntheyes and the 3D application shift every keyframe, so set the scene frame rate before solving.

## FAQ

### How does Syntheyes handle lens distortion?

Syntheyes includes a lens distortion model you solve alongside the camera, and the solved distortion can be applied or removed on export depending on the target application.

### Can I import footage that is not a plain image sequence?

Yes, Syntheyes reads QuickTime and AVI movie files as well as image sequences, though image sequences are preferred for longer shots because scrubbing is faster.

### What does the solve error number mean in Syntheyes?

Solve error is the average pixel distance between tracked features and their reprojected positions, and lower values indicate a better fit between the solve and the footage.

### Does Syntheyes support multi-camera or stereo shots?

Syntheyes can solve multiple cameras together and export linked camera rigs, which is useful for stereo plates and multi-camera setups sharing a scene.

## Notes

Syntheyes is a trademark of Boris FX, Inc. Windows is a trademark of Microsoft Corporation. Feature names, menus, and export formats described here follow current Syntheyes releases and may differ in older versions.

<!-- m:7807c651c4 -->

