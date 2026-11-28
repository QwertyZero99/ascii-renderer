# ascii-renderer
this is a simple little ascii renderer i made in rust. it renders obj files to the terminal, and rotates them around their origin
to run just use `cargo run`, or add a `--` and the parameters

# command line parameters
- `--file` you can provide an obj file. keep it low-poly or else it looks bad
- `--scale` the amount to scale the model up by, default is 40
- `--camera_distance` the distance of the camera from the model

# notes
- if you can't see it then mess around with the scale
- since it rotates around the model origin, if your model has a local origin in a weird spot it can look funny
- cat model from [sketchfab.com/3d-models/cat-by-sumpitueslag-93ea9cf8b1ea4f74ad5ee47447f336f1](https://sketchfab.com/3d-models/cat-by-sumpitueslag-93ea9cf8b1ea4f74ad5ee47447f336f1) credit to creator
- no ai used for code btw
