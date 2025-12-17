### Test with Python 3.13 (works)
```
uv venv --python 3.13
source .venv/bin/activate
uv pip install vendor/bpy-5.0.0-cp313-cp313-manylinux_2_34_x86_64.whl --force-reinstall
cargo run
```

### Test with Python 3.14 (fails)
```
deactivate && rm -rf .venv
uv venv --python 3.14
source .venv/bin/activate
uv pip install vendor/bpy-5.0.0-cp314-cp314-manylinux_2_34_x86_64.whl --force-reinstall
cargo run
```