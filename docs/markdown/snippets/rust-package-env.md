## `env` keyword argument for Rust package build targets

The `library()`, `executable()`, `proc_macro()` and `shared_module()` methods
of the Rust module's package objects accept a dictionary of environment
variables to set while compiling the crate:

```meson
pkg = import('rust').workspace().package()
pkg.executable(env: {'CARGO_PKG_NAME': 'helloworld'})
```

The `env()` method of package objects now accepts the names of the variables
to return; calling it without arguments is now deprecated:

```meson
pkg.executable(env: pkg.env('CARGO_PKG_NAME', 'CARGO_PKG_VERSION'))
```

In Cargo subprojects, `meson/meson.build` can set the `env` variable in the same
way:

```meson
env = pkg_obj.env('CARGO_PKG_VERSION')
env += {'GREETING': 'hello'}
```
