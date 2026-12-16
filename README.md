# PhotoCraft for Android

Unofficial Android build of [PhotoCraft](https://github.com/storytold/photocraft). Not affiliated with ArtCraft / Storytold.

## Get the APK

Download it from this repository’s [Releases](https://github.com/mounsokdara/artcraft-android/releases), or from the latest **Build APKs** run.

## Release

Push a `v*` tag, or run the **Release** workflow. It builds, signs and publishes the APK.

## Build from source

```bash
bash build.sh -photocraft
```

Signing is described in [signing/README.md](signing/README.md).

## Phone layout

On screens under 600 dp the app uses a larger UI scale, hides the side panels, and adds a bottom bar with Undo, Redo, Fit and Layers.
