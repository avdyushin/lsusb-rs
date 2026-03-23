use libc::{mach_port_t, KERN_SUCCESS, MACH_PORT_NULL};
use objc2_core_foundation::{CFRetained, CFString, ConcreteType, CFUUID};
use objc2_io_kit::{
    io_iterator_t, io_registry_entry_t, io_service_t, kIORegistryIterateParents,
    kIORegistryIterateRecursively, kIOServicePlane, kIOUSBPlane, IOCFPlugInInterface,
    IOCreatePlugInInterfaceForService, IOIteratorNext, IOMainPort, IORegistryEntryCreateIterator,
    IORegistryEntryGetChildIterator, IORegistryEntryGetName, IORegistryEntrySearchCFProperty,
    IORegistryGetRootEntry, IOUSBDeviceInterface,
};
use std::mem::MaybeUninit;

type SInt32 = i32;

pub fn k_io_usb_device_user_client_type_id() -> Option<CFRetained<CFUUID>> {
    CFUUID::with_bytes(
        None, 0x9d, 0xc7, 0xb7, 0x80, 0x9e, 0xc0, 0x11, 0xd4, 0xa5, 0x4f, 0x00, 0x0a, 0x27, 0x05,
        0x28, 0x61,
    )
}

pub fn k_io_cfplugin_interface_id() -> Option<CFRetained<CFUUID>> {
    CFUUID::with_bytes(
        None, 0xc2, 0x44, 0xe8, 0x58, 0x10, 0x9c, 0x11, 0xd4, 0x91, 0xd4, 0x00, 0x50, 0xe4, 0xc6,
        0x42, 0x6f,
    )
}

pub fn k_io_usb_device_interface_id() -> Option<CFRetained<CFUUID>> {
    CFUUID::with_bytes(
        None, 0x5c, 0x81, 0x87, 0xd0, 0x9e, 0xf3, 0x11, 0xd4, 0x8b, 0x45, 0x00, 0x0a, 0x27, 0x05,
        0x28, 0x61,
    )
}

pub fn io_registry_get_property<T: ConcreteType>(
    entry: io_registry_entry_t,
    property: &'static str,
) -> Option<CFRetained<T>> {
    unsafe {
        IORegistryEntrySearchCFProperty(
            entry,
            kIOServicePlane.as_ptr().cast_mut() as *mut [i8; 128],
            Some(&*CFString::from_static_str(property)),
            None,
            kIORegistryIterateRecursively | kIORegistryIterateParents,
        )?
        .downcast::<T>()
        .ok()
    }
}

pub fn io_iterator_next(iterator: io_iterator_t) -> Option<io_service_t> {
    match IOIteratorNext(iterator) {
        0 => None,
        reference => reference.into(),
    }
}

pub fn io_main_port() -> Result<mach_port_t, String> {
    let mut main_port = MaybeUninit::<mach_port_t>::uninit();
    unsafe {
        let result = IOMainPort(MACH_PORT_NULL as u32, main_port.as_mut_ptr());
        if main_port.as_ptr().is_null() || result != KERN_SUCCESS {
            Err(format!("IOMainPort returned {:x}", result).to_string())
        } else {
            Ok(main_port.assume_init())
        }
    }
}

pub fn io_registry_get_root_entry(main_port: mach_port_t) -> Result<io_registry_entry_t, String> {
    match IORegistryGetRootEntry(main_port) {
        0 => Err("IORegistryGetRootEntry returned 0".to_string()),
        pointer => Ok(pointer),
    }
}

pub fn io_registry_entry_create_iterator(
    entry: io_registry_entry_t,
) -> Result<io_iterator_t, String> {
    let mut iter = MaybeUninit::<io_iterator_t>::uninit();
    unsafe {
        let result = IORegistryEntryCreateIterator(
            entry,
            kIOUSBPlane.as_ptr().cast_mut() as *mut [i8; 128],
            kIORegistryIterateRecursively,
            iter.as_mut_ptr(),
        );
        if iter.as_ptr().is_null() || result != KERN_SUCCESS {
            Err(format!("IORegistryEntryCreateIterator returned {:x}", result).to_string())
        } else {
            Ok(iter.assume_init())
        }
    }
}

pub fn io_create_plugin_interface(service: io_service_t) -> Option<*mut *mut IOCFPlugInInterface> {
    let mut plugin = MaybeUninit::<*mut *mut IOCFPlugInInterface>::uninit();
    let mut score: SInt32 = 0;
    unsafe {
        let result = IOCreatePlugInInterfaceForService(
            service,
            Some(&k_io_usb_device_user_client_type_id().unwrap()),
            Some(&k_io_cfplugin_interface_id().unwrap()),
            plugin.as_mut_ptr(),
            &mut score,
        );

        if plugin.as_ptr().is_null() || result != KERN_SUCCESS {
            None
        } else {
            Some(plugin.assume_init())
        }
    }
}

pub fn io_registry_entry_get_name(service: io_service_t) -> String {
    let mut i8buf = [0i8; 128];
    unsafe { IORegistryEntryGetName(service, &mut i8buf) };
    let u8buf = unsafe { std::mem::transmute::<[i8; 128], [u8; 128]>(i8buf) };
    std::str::from_utf8(&u8buf).unwrap_or_default().to_string()
}

pub fn io_register_find_all_children(entry: io_registry_entry_t) -> Vec<mach_port_t> {
    let mut vec = Vec::<mach_port_t>::new();
    io_register_traverse_children(entry, &mut vec);
    vec
}

fn io_register_traverse_children(entry: io_registry_entry_t, vec: &mut Vec<mach_port_t>) {
    let mut iterator = MaybeUninit::<io_iterator_t>::uninit();
    unsafe {
        let result = IORegistryEntryGetChildIterator(
            entry,
            kIOServicePlane.as_ptr().cast_mut() as *mut [i8; 128],
            iterator.as_mut_ptr(),
        );
        if !iterator.as_ptr().is_null() && result == KERN_SUCCESS {
            while let Some(child) = io_iterator_next(iterator.assume_init()) {
                vec.push(child);
                io_register_traverse_children(child, vec);
            }
        }
    }
}

pub fn plugin_query_interface(
    plugin: *mut *mut IOCFPlugInInterface,
) -> Option<*mut *mut IOUSBDeviceInterface> {
    let mut device = MaybeUninit::<*mut *mut IOUSBDeviceInterface>::uninit();
    unsafe {
        let result = (**plugin).QueryInterface.unwrap()(
            plugin as _,
            k_io_usb_device_interface_id().unwrap().uuid_bytes(),
            device.as_mut_ptr() as _,
        );
        if device.as_ptr().is_null() || result < 0 {
            None
        } else {
            Some(device.assume_init())
        }
    }
}
