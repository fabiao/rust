use crate::spec::{StdCrate, StdSupport, Target, TargetMetadata, TargetOptions, base};

pub(crate) fn target() -> Target {
    let aarch64 = super::aarch64_unknown_none::target();
    Target {
        metadata: TargetMetadata {
            description: Some("ASK on AArch64".into()),
            tier: Some(3),
            host_tools: Some(false),
            std: Some(true),
            standard_library_support: StdSupport::from_crate(StdCrate::Std),
        },
        options: TargetOptions {
            features: aarch64.options.features,
            max_atomic_width: aarch64.options.max_atomic_width,
            pre_link_args: aarch64.options.pre_link_args,
            ..base::ask::opts()
        },
        ..aarch64
    }
}
