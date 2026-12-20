# SPDX-License-Identifier: Apache-2.0
"""The Rust and Go harnesses built for x86-64-v3 (docs/bench/PROTOCOL.md).

Rattle compiles all of roarproof for x86-64-v3, so the other libraries are
also measured built for that level. For C a `-march` in `copts` is enough. For
Rust the flag has to reach every crate, the library's included, and Go takes
its level from the target platform, so both need a transition.
"""

def _rust_v3(_settings, _attr):
    return {"@rules_rust//rust/settings:extra_rustc_flags": ["-Ctarget-cpu=x86-64-v3"]}

_rust_v3_transition = transition(
    implementation = _rust_v3,
    inputs = [],
    outputs = ["@rules_rust//rust/settings:extra_rustc_flags"],
)

def _go_v3(_settings, _attr):
    return {"//command_line_option:platforms": [str(Label("//experiments/bench:linux_x86_64_v3"))]}

_go_v3_transition = transition(
    implementation = _go_v3,
    inputs = [],
    outputs = ["//command_line_option:platforms"],
)

def _link_impl(ctx):
    dep = ctx.attr.binary
    dep = dep[0] if type(dep) == "list" else dep
    exe = dep[DefaultInfo].files_to_run.executable
    out = ctx.actions.declare_file(ctx.label.name)
    ctx.actions.symlink(output = out, target_file = exe, is_executable = True)
    return [DefaultInfo(executable = out, files = depset([out]))]

def _level_rule(t):
    return rule(
        implementation = _link_impl,
        executable = True,
        attrs = {"binary": attr.label(cfg = t, executable = True, mandatory = True)},
    )

rust_v3_binary = _level_rule(_rust_v3_transition)
go_v3_binary = _level_rule(_go_v3_transition)
