pub mod io_kit_helpers;
use objc2_core_foundation::{CFNumber, CFString};
use objc2_io_kit::IOObjectRelease;

use crate::io_kit_helpers::{
    io_create_plugin_interface, io_iterator_next, io_main_port, io_registry_entry_create_iterator,
    io_registry_get_property, io_registry_get_root_entry, plugin_query_interface,
};

fn main() {
    let main_port = io_main_port().expect("Failed to get main port");
    let entry = io_registry_get_root_entry(main_port).expect("Failed to get root entry");
    let iter = io_registry_entry_create_iterator(entry).expect("Failed to create iterator");

    while let Some(service) = io_iterator_next(iter) {
        let Some(plugin) = io_create_plugin_interface(service) else {
            continue;
        };
        IOObjectRelease(service);

        let maybe_device = plugin_query_interface(plugin);
        unsafe {
            (**plugin).Release.unwrap()(plugin as _);
        }

        let Some(device) = maybe_device else {
            continue;
        };

        let name = io_registry_get_property::<CFString>(service, "USB Product Name")
            .unwrap_or(CFString::from_static_str("<unknown>"));

        let vendor = io_registry_get_property::<CFString>(service, "USB Vendor Name")
            .unwrap_or(CFString::from_static_str("<unknown>"));

        let location_id = io_registry_get_property::<CFNumber>(service, "locationID")
            .unwrap_or(CFNumber::new_i32(0))
            .as_i32()
            .unwrap();

        let address = io_registry_get_property::<CFNumber>(service, "USB Address")
            .unwrap_or(CFNumber::new_i32(0))
            .as_i32()
            .unwrap();

        let vid = unsafe {
            let mut vid: u16 = 0;
            (**device).GetDeviceVendor.unwrap()(device as _, &mut vid);
            vid
        };

        let pid = unsafe {
            let mut pid: u16 = 0;
            (**device).GetDeviceProduct.unwrap()(device as _, &mut pid);
            pid
        };

        unsafe {
            (**device).Release.unwrap()(device as _);
        }

        println!(
            "0x{:08x}:0x{:02x} {:04x}:{:04x} {} ({})",
            location_id, address, vid, pid, name, vendor
        );
    }
    IOObjectRelease(iter);
}
