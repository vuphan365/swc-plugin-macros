#![allow(clippy::not_unsafe_ptr_arg_deref)]

use swc_core::{
    ecma::ast::Program,
    plugin::{
        metadata::TransformPluginMetadataContextKind, plugin_transform,
        proxies::TransformPluginProgramMetadata,
    },
};

#[plugin_transform]
fn process_transform(mut program: Program, metadata: TransformPluginProgramMetadata) -> Program {
    let config = serde_json::from_str::<swc_plugin_macros_transform::Config>(
        &metadata
            .get_transform_plugin_config()
            .expect("failed to get plugin config for swc-plugin-macros"),
    )
    .expect("invalid config for swc-plugin-macros");

    let filename = metadata.get_context(&TransformPluginMetadataContextKind::Filename);

    program.mutate(swc_plugin_macros_transform::swc_plugin_macros(
        &config,
        filename.as_deref(),
    ));

    program
}
