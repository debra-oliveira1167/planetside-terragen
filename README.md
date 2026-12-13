<h1 align="center">Planetside Terragen - Procedural Landscape Renderer on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-23a5d5?style=flat&labelColor=1f2328" alt="Version 2026"></p>

<p align="center"><i>Planetside Terragen - procedural terrain, sky generation, landscape rendering, node networks</i></p>

<p align="center"><img src="./assets/cover.png" alt="Planetside Terragen on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Click to Install</h2>

<p align="center">
  <a href="https://debra-oliveira1167.github.io/planetside-terragen/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Planetside Terragen
​
Planetside Terragen is a landscape rendering application from Planetside Software for Windows. It builds terrain, water, atmosphere, and clouds from procedural noise functions and node-based shaders, then renders stills and animations with a physically based renderer.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Quad-core 2.5 GHz | 8-core or higher |
| RAM | 8 GB | 32 GB or more |
| GPU | OpenGL 4.0 capable | DirectX 12 capable with 8 GB VRAM |
| Storage | 2 GB free space | SSD with 20 GB free for caches and output |
| Terrain detail | Heightfield 1024 x 1024 | Heightfield 4096 x 4096 or higher |

## Recipes

### Recipe 1: Build a mountain range from a heightfield

Start from noise and shape it into ridgelines you can render.

1. Open the Terrain group and add a Heightfield Shader.
2. Attach a Power Fractal to the heightfield's Height input and set Feature Scale to 2000 m.
3. Insert an Alpine Fractal as a second input, blended at 40 percent.
4. Click the heightfield node and press the Render Preview button in the 3D Preview to inspect the silhouette.

**Gotcha:** Feature Scale below 500 m produces noisy gravel rather than readable ridgelines at camera distance.

### Recipe 2: Replace procedural terrain with a DEM file

Use real elevation data instead of generated noise.
​
1. Add a Heightfield Load node under the Terrain group.
2. Browse to your GeoTIFF or TER terrain file and set the vertical scale in meters.
3. Connect the loader to the Height input of an existing heightfield shader.
4. Set the terrain extents in the Heightfield Load node to match the source dataset.

**Gotcha:** Mismatched extents between the DEM and the heightfield shader skew the terrain into stretched shapes.

### Recipe 3: Set up a sky and sun for a golden hour render

Swap the default atmosphere for a warm low sun.

1. Select the Atmosphere node and open the Sun tab.
2. Set Sun Elevation to about 8 degrees and Sun Azimuth to your preferred direction.
3. Add a Cloud Layer node under Atmosphere and raise Coverage to roughly 0.45.
4. Enable Ray Traced Shadows on the Render node and preview the result.

**Gotcha:** Sun Elevation under 2 degrees disables the atmosphere's shadow sampling and flattens the lighting.

### Recipe 4: Populate a valley with instanced trees

Scatter objects over a surface without modeling each one.

1. Add a Population node and connect it to the terrain and surface shader.
2. Load a tree object as the instance source and set Density to 0.002 per square meter.
3. Use an Altitude Constraint to keep instances between 100 m and 900 m.
4. Set the instance rotation to random within 15 degrees to break the grid pattern.

**Gotcha:** Density values above 0.01 with high-poly instances exhaust RAM before rendering starts.

### Recipe 5: Render a short camera flythrough to disk

Produce an animation from a moving camera path.

1. Select the Camera node and set the keyframes for position and target in the Animation panel.
2. Open the Render node and choose Image Sequence under Output.
3. Set the frame range and resolution, then pick EXR as the file format.
4. Click Render Animation and monitor progress in the Render Messages window.

**Gotcha:** Changing the camera after the queue starts does not update already-rendered frames in the sequence.

### Recipe 6: Save and reuse a shader network as a clip file

Move a finished node graph into another project.

1. Box-select the nodes you want to keep in the network view.
2. Right-click the selection and choose Save as Clip File.
3. Name the .tgc file and store it in your project clips folder.
4. In a new project, right-click the network canvas and pick Insert Clip File.

**Gotcha:** Clip files do not carry over linked image maps or external objects, so re-link them after insertion.

## FAQ

### How do I reduce render times on a complex scene?

Lower the Render Quality slider and reduce Atmosphere Samples first, since atmosphere sampling dominates most outdoor scenes. Disable Ray Traced Shadows for previews and re-enable them only for the final render.

### Can I import heightfield data from GIS sources?

Yes. Heightfield Load accepts common raster formats including GeoTIFF when the vertical scale and extents are set correctly. Large datasets may need downsampling before import to keep memory use reasonable.

### What file formats can Planetside Terragen export?

The Render node writes EXR, TIFF, PNG, and JPEG for stills, plus image sequences for animation. Depth and alpha channels are available in EXR output for compositing.

### How do I share a scene without shipping my object libraries?
​
Use Save with Assets or bundle the project and its referenced files into an archive from the File menu. Recipients then extract the archive and open the project file, keeping relative paths intact.
​
## Notes

Planetside Terragen is a product of Planetside Software. Windows and DirectX are trademarks of Microsoft Corporation. Other product names mentioned are the property of their respective owners.

<!-- m:e22eb0bb05 -->

