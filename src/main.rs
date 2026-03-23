pub mod io_kit_helpers;
use objc2_core_foundation::{CFNumber, CFString};
use objc2_io_kit::IOObjectRelease;

use crate::io_kit_helpers::{
    io_create_plugin_interface, io_iterator_next, io_main_port, io_register_find_all_children,
    io_registry_entry_create_iterator, io_registry_get_property, io_registry_get_root_entry,
};

fn main() {
    let main_port = io_main_port().expect("Failed to get main port");
    let entry = io_registry_get_root_entry(main_port).expect("Failed to get root entry");
    let iter = io_registry_entry_create_iterator(entry).expect("Failed to create iterator");

    while let Some(service) = io_iterator_next(iter) {
        let Some(plugin) = io_create_plugin_interface(service) else {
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

        let vid = io_registry_get_property::<CFNumber>(service, "idVendor")
            .unwrap_or(CFNumber::new_i32(0))
            .as_i32()
            .unwrap();

        let pid = io_registry_get_property::<CFNumber>(service, "idProduct")
            .unwrap_or(CFNumber::new_i32(0))
            .as_i32()
            .unwrap();

        let ports = io_register_find_all_children(service)
            .iter()
            .flat_map(|&child| io_registry_get_property::<CFString>(child, "IODialinDevice"))
            .map(|port| port.to_string())
            .reduce(|acc, elem| acc + ", " + &elem)
            .unwrap_or("".to_string());

        println!(
            "0x{:08x}:0x{:02x} {:04x}:{:04x} {} ({}) {}",
            location_id, address, vid, pid, name, vendor, ports
        );

        unsafe {
            (**plugin).Release.unwrap()(plugin as _);
        }
        IOObjectRelease(service);
    }
    IOObjectRelease(iter);
}
