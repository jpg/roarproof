# SPDX-License-Identifier: Apache-2.0

"""Third-party code and data for the benchmarks, each pinned by SHA-256.

The pins themselves are in MODULE.bazel; these rules only fetch and lay out.
"""

def _croaring_impl(ctx):
    ctx.download(url = ctx.attr.c_url, output = "roaring.c", sha256 = ctx.attr.c_sha256)
    ctx.download(url = ctx.attr.h_url, output = "roaring.h", sha256 = ctx.attr.h_sha256)
    ctx.file("BUILD.bazel", """\
exports_files(["roaring.c", "roaring.h"])
""")

croaring_amalgamation = repository_rule(
    implementation = _croaring_impl,
    doc = "CRoaring's amalgamated roaring.c and roaring.h, from a release's assets.",
    attrs = {
        "c_url": attr.string(mandatory = True),
        "c_sha256": attr.string(mandatory = True),
        "h_url": attr.string(mandatory = True),
        "h_sha256": attr.string(mandatory = True),
    },
)

def _datasets_impl(ctx):
    ctx.download_and_extract(
        url = ctx.attr.url,
        sha256 = ctx.attr.sha256,
        stripPrefix = ctx.attr.strip_prefix,
    )
    ctx.file("BUILD.bazel", """\
exports_files(glob(["*.zip"]))
""")

real_datasets = repository_rule(
    implementation = _datasets_impl,
    doc = "RoaringBitmap/real-roaring-datasets at one commit: a zip of text files per data set.",
    attrs = {
        "url": attr.string(mandatory = True),
        "sha256": attr.string(mandatory = True),
        "strip_prefix": attr.string(mandatory = True),
    },
)
