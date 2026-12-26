class_name Skins
## Player skins: ordinary 64x64 pictures, slim or classic, from the game and from the
## person playing. Their own go in the `skins` folder of the game's data folder.

const OURS := "res://assets/skins/"
const THEIRS := "user://skins/"

static var _thumbs := {}


## Every skin there is, as {name, path, own}.
static func all() -> Array:
	DirAccess.make_dir_recursive_absolute(THEIRS)
	var v := []
	for own in [true, false]:
		var dir: String = THEIRS if own else OURS
		var seen := {}
		for f in DirAccess.get_files_at(dir):
			# an exported game keeps only the import record beside a picture
			var n := f.trim_suffix(".import").trim_suffix(".remap")
			if n.get_extension().to_lower() == "png" and not seen.has(n):
				seen[n] = true
				v.append({"name": n.get_basename(), "path": dir + n, "own": own})
	return v


static func picture(path: String) -> Image:
	var im: Image = null
	if path.begins_with("res://"):
		var t := load(path) as Texture2D
		im = t.get_image() if t else null
	else:
		im = Image.load_from_file(ProjectSettings.globalize_path(path))
	if im == null:
		return null
	if im.is_compressed():
		im.decompress()
	im.convert(Image.FORMAT_RGBA8)
	return im


## Put it on somebody. Returns what was wrong with it, or nothing.
static func wear(world: BloomWorld, id: int, skin: Dictionary) -> String:
	var im := picture(skin["path"])
	if im == null:
		return "That picture could not be opened."
	return world.wear_skin(id, skin["name"], im.get_width(), im.get_height(), im.get_data())


## The front of it, as it would be worn.
static func thumb(path: String) -> Texture2D:
	if _thumbs.has(path):
		return _thumbs[path]
	var im := picture(path)
	if im == null or im.get_width() % 64 != 0:
		return null
	if im.get_width() > 64:
		im.resize(64, im.get_height() * 64 / im.get_width(), Image.INTERPOLATE_NEAREST)
	var old := im.get_height() < 64
	var slim := not old and im.get_pixel(54, 20).a < 0.5
	var a := 3 if slim else 4
	var o := Image.create_empty(16, 32, false, Image.FORMAT_RGBA8)
	var put := func(x: int, y: int, w: int, h: int, tx: int, ty: int):
		o.blend_rect(im, Rect2i(x, y, w, h), Vector2i(tx, ty))
	put.call(8, 8, 8, 8, 4, 0)
	put.call(20, 20, 8, 12, 4, 8)
	put.call(44, 20, a, 12, 4 - a, 8)
	put.call(4, 20, 4, 12, 4, 20)
	if old:
		put.call(44, 20, a, 12, 12, 8)
		put.call(4, 20, 4, 12, 8, 20)
	else:
		put.call(36, 52, a, 12, 12, 8)
		put.call(20, 52, 4, 12, 8, 20)
		put.call(20, 36, 8, 12, 4, 8)
		put.call(44, 36, a, 12, 4 - a, 8)
		put.call(52, 52, a, 12, 12, 8)
		put.call(4, 36, 4, 12, 4, 20)
		put.call(4, 52, 4, 12, 8, 20)
	put.call(40, 8, 8, 8, 4, 0)
	var t := ImageTexture.create_from_image(o)
	_thumbs[path] = t
	return t


static func open_folder() -> void:
	DirAccess.make_dir_recursive_absolute(THEIRS)
	OS.shell_open(ProjectSettings.globalize_path(THEIRS))
