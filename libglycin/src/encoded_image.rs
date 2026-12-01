use gio::prelude::*;
use glib::ffi::{GBytes, GType};
use glib::translate::*;
use glycin_core::gobject;

pub type GlyEncodedImage = <gobject::GlyEncodedImage as ObjectType>::GlibType;

#[unsafe(no_mangle)]
pub extern "C" fn gly_encoded_image_get_type() -> GType {
    <gobject::GlyEncodedImage as StaticType>::static_type().into_glib()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_encoded_image_get_data(
    encoded_image: *mut GlyEncodedImage,
) -> *mut GBytes {
    unsafe {
        let encoded_image = gobject::GlyEncodedImage::from_glib_ptr_borrow(&encoded_image);
        encoded_image.data().into_glib_ptr()
    }
}
