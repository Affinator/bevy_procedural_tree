### v0.5
* migrate to bevy 0.20
* update fastrand
* update bevy-inspector-egui to latest 0.20-compatible rev
* implement `FromTemplate` for `Tree` so trees can be spawned via Bevy Scene Notation (e.g. `bsn! { Tree { seed: 1, ... } }`)

### v0.4
* migrate to bevy 0.19
* therefore split up TreeMeshSettings into one component and one resource (now called GlobalTreeMeshSettings)

### v0.3
* migrate to bevy 0.18

### v0.2
* migrate to bevy 0.17
* made feature "perf_ui" optional in showroom example
* removed iyes_perf_ui dependency (and use the bevy FpsOverlayPlugin instead)

### v0.1.2
* Made `generate_tree_meshes()` public, to be used without the `TreeProceduralGenerationPlugin`

### v0.1.1
* Nicer Readme.md with pictures

### v0.1
* Initial release