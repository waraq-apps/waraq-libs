//! The waraq libraries in one dependency. Turn on one feature per crate and `ui` for their
//! egui side; import through `waraq::<crate>`.
#![warn(missing_docs)]

pub mod egui_fork;

#[cfg(all(feature = "ui-system_fonts", target_arch = "wasm32"))]
compile_error!("`ui-system_fonts` is desktop-only: the system font index needs fontique, which has no web build");
#[cfg(feature = "ui")]
pub use egui;
#[cfg(feature = "aaf")]
pub use waraq_aaf as aaf;
#[cfg(feature = "aep")]
pub use waraq_aep as aep;
#[cfg(feature = "affinity")]
pub use waraq_affinity as affinity;
#[cfg(feature = "ai")]
pub use waraq_ai as ai;
#[cfg(feature = "ai-core")]
pub use waraq_ai_core as ai_core;
#[cfg(feature = "android-res")]
pub use waraq_android_res as android_res;
#[cfg(feature = "aniwaraq-format")]
pub use waraq_aniwaraq_format as aniwaraq_format;
#[cfg(feature = "asr")]
pub use waraq_asr as asr;
#[cfg(feature = "assuan")]
pub use waraq_assuan as assuan;
#[cfg(feature = "atomic")]
pub use waraq_atomic as atomic;
#[cfg(feature = "audio")]
pub use waraq_audio as audio;
#[cfg(feature = "audio-dsp")]
pub use waraq_audio_dsp as audio_dsp;
#[cfg(feature = "automation")]
pub use waraq_automation as automation;
#[cfg(feature = "avid-media-composer")]
pub use waraq_avid_media_composer as avid_media_composer;
pub use waraq_behavior as behavior;
#[cfg(feature = "ber")]
pub use waraq_ber as ber;
#[cfg(feature = "browse")]
pub use waraq_browse as browse;
#[cfg(feature = "captions")]
pub use waraq_captions as captions;
#[cfg(feature = "cdr")]
pub use waraq_cdr as cdr;
#[cfg(feature = "cfb")]
pub use waraq_cfb as cfb;
#[cfg(feature = "cloud")]
pub use waraq_cloud as cloud;
#[cfg(feature = "cloud-local")]
pub use waraq_cloud_local as cloud_local;
#[cfg(feature = "cloud-ui")]
pub use waraq_cloud_ui as cloud_ui;
#[cfg(feature = "cms")]
pub use waraq_cms as cms;
#[cfg(feature = "codepage")]
pub use waraq_codepage as codepage;
#[cfg(feature = "color")]
pub use waraq_color as color;
#[cfg(feature = "color-transform")]
pub use waraq_color_transform as color_transform;
#[cfg(feature = "color-ui")]
pub use waraq_color_ui as color_ui;
#[cfg(feature = "control")]
pub use waraq_control as control;
#[cfg(feature = "control-protocol")]
pub use waraq_control_protocol as control_protocol;
#[cfg(feature = "crop-geom")]
pub use waraq_crop_geom as crop_geom;
#[cfg(feature = "crs")]
pub use waraq_crs as crs;
#[cfg(feature = "crw")]
pub use waraq_crw as crw;
#[cfg(feature = "csv")]
pub use waraq_csv as csv;
#[cfg(feature = "dav")]
pub use waraq_dav as dav;
#[cfg(feature = "dds")]
pub use waraq_dds as dds;
#[cfg(feature = "deckwaraq-format")]
pub use waraq_deckwaraq_format as deckwaraq_format;
#[cfg(feature = "designwaraq-format")]
pub use waraq_designwaraq_format as designwaraq_format;
#[cfg(feature = "develop")]
pub use waraq_develop as develop;
#[cfg(feature = "develop-model")]
pub use waraq_develop_model as develop_model;
#[cfg(feature = "dex")]
pub use waraq_dex as dex;
#[cfg(feature = "dialogs")]
pub use waraq_dialogs as dialogs;
#[cfg(feature = "doc")]
pub use waraq_doc as doc;
#[cfg(feature = "doc-binary")]
pub use waraq_doc_binary as doc_binary;
#[cfg(feature = "docpath")]
pub use waraq_docpath as docpath;
#[cfg(feature = "document-bundle")]
pub use waraq_document_bundle as document_bundle;
#[cfg(feature = "docx")]
pub use waraq_docx as docx;
#[cfg(feature = "dpx")]
pub use waraq_dpx as dpx;
#[cfg(feature = "draw")]
pub use waraq_draw as draw;
#[cfg(feature = "drawingml")]
pub use waraq_drawingml as drawingml;
#[cfg(feature = "dwg")]
pub use waraq_dwg as dwg;
#[cfg(feature = "dxf")]
pub use waraq_dxf as dxf;
#[cfg(feature = "ease")]
pub use waraq_ease as ease;
#[cfg(feature = "ecproj-format")]
pub use waraq_ecproj_format as ecproj_format;
#[cfg(feature = "elf")]
pub use waraq_elf as elf;
#[cfg(feature = "eps")]
pub use waraq_eps as eps;
#[cfg(feature = "epub")]
pub use waraq_epub as epub;
#[cfg(feature = "esign")]
pub use waraq_esign as esign;
#[cfg(feature = "evm")]
pub use waraq_evm as evm;
#[cfg(feature = "ews")]
pub use waraq_ews as ews;
#[cfg(feature = "exr")]
pub use waraq_exr as exr;
#[cfg(feature = "fcproj-format")]
pub use waraq_fcproj_format as fcproj_format;
#[cfg(feature = "fig")]
pub use waraq_fig as fig;
#[cfg(feature = "figma-rest")]
pub use waraq_figma_rest as figma_rest;
#[cfg(feature = "figwaraq-format")]
pub use waraq_figwaraq_format as figwaraq_format;
#[cfg(feature = "file-formats")]
pub use waraq_file_formats as file_formats;
#[cfg(feature = "flags")]
pub use waraq_flags as flags;
#[cfg(feature = "flow")]
pub use waraq_flow as flow;
#[cfg(feature = "font-catalog")]
pub use waraq_font_catalog as font_catalog;
#[cfg(feature = "font-manager")]
pub use waraq_font_manager as font_manager;
#[cfg(feature = "font-os-windows")]
pub use waraq_font_os_windows as font_os_windows;
#[cfg(feature = "font-store")]
pub use waraq_font_store as font_store;
#[cfg(feature = "font-subset")]
pub use waraq_font_subset as font_subset;
#[cfg(feature = "format")]
pub use waraq_format as format;
#[cfg(feature = "frame")]
pub use waraq_frame as frame;
#[cfg(feature = "gainmap")]
pub use waraq_gainmap as gainmap;
#[cfg(feature = "gcode")]
pub use waraq_gcode as gcode;
#[cfg(feature = "geom")]
pub use waraq_geom as geom;
#[cfg(feature = "gif")]
pub use waraq_gif as gif;
#[cfg(feature = "gpu")]
pub use waraq_gpu as gpu;
#[cfg(feature = "gpu-device")]
pub use waraq_gpu_device as gpu_device;
#[cfg(feature = "gpu-null")]
pub use waraq_gpu_null as gpu_null;
#[cfg(feature = "gpu-providers")]
pub use waraq_gpu_providers as gpu_providers;
#[cfg(feature = "gpu-wgpu")]
pub use waraq_gpu_wgpu as gpu_wgpu;
#[cfg(feature = "gpu-yuv")]
pub use waraq_gpu_yuv as gpu_yuv;
#[cfg(feature = "gridwaraq-format")]
pub use waraq_gridwaraq_format as gridwaraq_format;
#[cfg(feature = "gzip")]
pub use waraq_gzip as gzip;
#[cfg(feature = "har")]
pub use waraq_har as har;
#[cfg(feature = "hdr")]
pub use waraq_hdr as hdr;
#[cfg(feature = "heif")]
pub use waraq_heif as heif;
pub use waraq_host as host;
#[cfg(feature = "html")]
pub use waraq_html as html;
#[cfg(feature = "http-url")]
pub use waraq_http_url as http_url;
pub use waraq_i18n as i18n;
#[cfg(feature = "i18n-build")]
pub use waraq_i18n_build as i18n_build;
#[cfg(feature = "ical")]
pub use waraq_ical as ical;
#[cfg(feature = "idml")]
pub use waraq_idml as idml;
#[cfg(feature = "image-codecs")]
pub use waraq_image_codecs as image_codecs;
#[cfg(feature = "imaging")]
pub use waraq_imaging as imaging;
#[cfg(feature = "indd")]
pub use waraq_indd as indd;
#[cfg(feature = "ipc")]
pub use waraq_ipc as ipc;
#[cfg(feature = "ipp")]
pub use waraq_ipp as ipp;
#[cfg(feature = "java-class")]
pub use waraq_java_class as java_class;
#[cfg(feature = "jmap")]
pub use waraq_jmap as jmap;
#[cfg(feature = "jpeg")]
pub use waraq_jpeg as jpeg;
#[cfg(feature = "jsonc")]
pub use waraq_jsonc as jsonc;
#[cfg(feature = "jsonrpc")]
pub use waraq_jsonrpc as jsonrpc;
#[cfg(feature = "jxl")]
pub use waraq_jxl as jxl;
#[cfg(feature = "keymap")]
pub use waraq_keymap as keymap;
#[cfg(feature = "kiwi")]
pub use waraq_kiwi as kiwi;
#[cfg(feature = "kra")]
pub use waraq_kra as kra;
#[cfg(feature = "latex")]
pub use waraq_latex as latex;
#[cfg(feature = "layers")]
pub use waraq_layers as layers;
#[cfg(feature = "lottie")]
pub use waraq_lottie as lottie;
#[cfg(feature = "macho")]
pub use waraq_macho as macho;
#[cfg(feature = "markdown")]
pub use waraq_markdown as markdown;
#[cfg(feature = "material-graph")]
pub use waraq_material_graph as material_graph;
#[cfg(feature = "materialx")]
pub use waraq_materialx as materialx;
#[cfg(feature = "math")]
pub use waraq_math as math;
#[cfg(feature = "mcmat")]
pub use waraq_mcmat as mcmat;
#[cfg(feature = "mcp")]
pub use waraq_mcp as mcp;
#[cfg(feature = "mcp-server")]
pub use waraq_mcp_server as mcp_server;
#[cfg(feature = "media")]
pub use waraq_media as media;
#[cfg(feature = "media-catalog")]
pub use waraq_media_catalog as media_catalog;
#[cfg(feature = "media-source")]
pub use waraq_media_source as media_source;
#[cfg(feature = "menu")]
pub use waraq_menu as menu;
#[cfg(feature = "mesh")]
pub use waraq_mesh as mesh;
#[cfg(feature = "mesh-ops")]
pub use waraq_mesh_ops as mesh_ops;
#[cfg(feature = "metadata")]
pub use waraq_metadata as metadata;
#[cfg(feature = "metafile")]
pub use waraq_metafile as metafile;
#[cfg(feature = "midi")]
pub use waraq_midi as midi;
#[cfg(feature = "mime")]
pub use waraq_mime as mime;
#[cfg(feature = "nest")]
pub use waraq_nest as nest;
#[cfg(feature = "nightly")]
pub use waraq_nightly as nightly;
#[cfg(feature = "odf")]
pub use waraq_odf as odf;
#[cfg(feature = "ods")]
pub use waraq_ods as ods;
#[cfg(feature = "offcrypto")]
pub use waraq_offcrypto as offcrypto;
#[cfg(feature = "opc")]
pub use waraq_opc as opc;
#[cfg(feature = "openpgp")]
pub use waraq_openpgp as openpgp;
#[cfg(feature = "ora")]
pub use waraq_ora as ora;
#[cfg(feature = "pages")]
pub use waraq_pages as pages;
#[cfg(feature = "palette")]
pub use waraq_palette as palette;
#[cfg(feature = "pathops")]
pub use waraq_pathops as pathops;
#[cfg(feature = "pbr")]
pub use waraq_pbr as pbr;
#[cfg(feature = "pcap")]
pub use waraq_pcap as pcap;
#[cfg(feature = "pdf")]
pub use waraq_pdf as pdf;
#[cfg(feature = "pdn")]
pub use waraq_pdn as pdn;
#[cfg(feature = "pe")]
pub use waraq_pe as pe;
#[cfg(feature = "penpot")]
pub use waraq_penpot as penpot;
#[cfg(feature = "pkcs7")]
pub use waraq_pkcs7 as pkcs7;
#[cfg(feature = "platform")]
pub use waraq_platform as platform;
#[cfg(feature = "plist")]
pub use waraq_plist as plist;
#[cfg(feature = "plotter")]
pub use waraq_plotter as plotter;
#[cfg(feature = "png")]
pub use waraq_png as png;
#[cfg(feature = "ppt-binary")]
pub use waraq_ppt_binary as ppt_binary;
#[cfg(feature = "pptx")]
pub use waraq_pptx as pptx;
#[cfg(feature = "prc")]
pub use waraq_prc as prc;
#[cfg(feature = "prepress")]
pub use waraq_prepress as prepress;
#[cfg(feature = "press-print")]
pub use waraq_press_print as press_print;
#[cfg(feature = "print")]
pub use waraq_print as print;
#[cfg(feature = "proof")]
pub use waraq_proof as proof;
#[cfg(feature = "proto")]
pub use waraq_proto as proto;
#[cfg(feature = "prproj")]
pub use waraq_prproj as prproj;
#[cfg(feature = "ps")]
pub use waraq_ps as ps;
#[cfg(feature = "psd")]
pub use waraq_psd as psd;
#[cfg(feature = "pst")]
pub use waraq_pst as pst;
#[cfg(feature = "pwaraq-bundle")]
pub use waraq_pwaraq_bundle as pwaraq_bundle;
#[cfg(feature = "pwaraq-format")]
pub use waraq_pwaraq_format as pwaraq_format;
#[cfg(feature = "quit")]
pub use waraq_quit as quit;
#[cfg(feature = "raster-codecs")]
pub use waraq_raster_codecs as raster_codecs;
#[cfg(feature = "raster3d")]
pub use waraq_raster3d as raster3d;
#[cfg(feature = "raw")]
pub use waraq_raw as raw;
#[cfg(feature = "review")]
pub use waraq_review as review;
#[cfg(feature = "rtf")]
pub use waraq_rtf as rtf;
#[cfg(feature = "sbs")]
pub use waraq_sbs as sbs;
#[cfg(feature = "scopes")]
pub use waraq_scopes as scopes;
#[cfg(feature = "score")]
pub use waraq_score as score;
#[cfg(feature = "settings")]
pub use waraq_settings as settings;
#[cfg(feature = "sf2")]
pub use waraq_sf2 as sf2;
#[cfg(feature = "shared-vec")]
pub use waraq_shared_vec as shared_vec;
#[cfg(feature = "sheet")]
pub use waraq_sheet as sheet;
#[cfg(feature = "shx")]
pub use waraq_shx as shx;
#[cfg(feature = "silhouette-studio")]
pub use waraq_silhouette_studio as silhouette_studio;
#[cfg(feature = "sketch")]
pub use waraq_sketch as sketch;
#[cfg(feature = "smime")]
pub use waraq_smime as smime;
#[cfg(feature = "snappy")]
pub use waraq_snappy as snappy;
#[cfg(feature = "sniff")]
pub use waraq_sniff as sniff;
#[cfg(feature = "sourcemap")]
pub use waraq_sourcemap as sourcemap;
#[cfg(feature = "sqlite")]
pub use waraq_sqlite as sqlite;
#[cfg(feature = "ssip")]
pub use waraq_ssip as ssip;
#[cfg(feature = "stencilwaraq-document")]
pub use waraq_stencilwaraq_document as stencilwaraq_document;
#[cfg(feature = "stencilwaraq-format")]
pub use waraq_stencilwaraq_format as stencilwaraq_format;
#[cfg(feature = "stream-codecs")]
pub use waraq_stream_codecs as stream_codecs;
#[cfg(feature = "suite-account")]
pub use waraq_suite_account as suite_account;
#[cfg(feature = "svg")]
pub use waraq_svg as svg;
#[cfg(feature = "swaraq-format")]
pub use waraq_swaraq_format as swaraq_format;
#[cfg(feature = "table")]
pub use waraq_table as table;
#[cfg(feature = "tablet")]
pub use waraq_tablet as tablet;
#[cfg(feature = "tar")]
pub use waraq_tar as tar;
#[cfg(feature = "text")]
pub use waraq_text as text;
#[cfg(feature = "texture")]
pub use waraq_texture as texture;
#[cfg(feature = "tga")]
pub use waraq_tga as tga;
pub use waraq_theme as theme;
#[cfg(feature = "theme-editor")]
pub use waraq_theme_editor as theme_editor;
#[cfg(feature = "theme-store")]
pub use waraq_theme_store as theme_store;
#[cfg(feature = "tiff")]
pub use waraq_tiff as tiff;
#[cfg(feature = "time")]
pub use waraq_time as time;
#[cfg(feature = "timeline")]
pub use waraq_timeline as timeline;
#[cfg(feature = "trace")]
pub use waraq_trace as trace;
#[cfg(feature = "tracked")]
pub use waraq_tracked as tracked;
#[cfg(feature = "twaraq")]
pub use waraq_twaraq as twaraq;
#[cfg(feature = "ui")]
pub use waraq_ui as ui;
#[cfg(feature = "update")]
pub use waraq_update as update;
#[cfg(feature = "usd")]
pub use waraq_usd as usd;
#[cfg(feature = "vcard")]
pub use waraq_vcard as vcard;
#[cfg(feature = "vectordrawable")]
pub use waraq_vectordrawable as vectordrawable;
#[cfg(feature = "vectorwaraq-format")]
pub use waraq_vectorwaraq_format as vectorwaraq_format;
#[cfg(feature = "video")]
pub use waraq_video as video;
#[cfg(feature = "wasm")]
pub use waraq_wasm as wasm;
#[cfg(feature = "wayland")]
pub use waraq_wayland as wayland;
#[cfg(feature = "web-api")]
pub use waraq_web_api as web_api;
#[cfg(feature = "web-host")]
pub use waraq_web_host as web_host;
#[cfg(feature = "webp")]
pub use waraq_webp as webp;
#[cfg(feature = "window")]
pub use waraq_window as window;
#[cfg(feature = "wordmodel")]
pub use waraq_wordmodel as wordmodel;
#[cfg(feature = "xcf")]
pub use waraq_xcf as xcf;
#[cfg(feature = "xfa")]
pub use waraq_xfa as xfa;
#[cfg(feature = "xfdf")]
pub use waraq_xfdf as xfdf;
#[cfg(feature = "xfl")]
pub use waraq_xfl as xfl;
#[cfg(feature = "xls")]
pub use waraq_xls as xls;
#[cfg(feature = "xlsx")]
pub use waraq_xlsx as xlsx;
#[cfg(feature = "xml")]
pub use waraq_xml as xml;
#[cfg(feature = "y4m")]
pub use waraq_y4m as y4m;
#[cfg(feature = "zip")]
pub use waraq_zip as zip;

/// The types an app imports first: the host handle, a dialog stack, the dialog outcome and the theme
/// tokens.
pub mod prelude {
    pub use waraq_host::{AppInfo, Host, Section};
    pub use waraq_theme::Tokens;
    #[cfg(feature = "ui")]
    pub use waraq_ui::{contract::Outcome, dialog::DialogStack};
}

#[cfg(test)]
extern crate self as waraq;

#[cfg(test)]
#[path = "../tests/main.rs"]
mod integration;
