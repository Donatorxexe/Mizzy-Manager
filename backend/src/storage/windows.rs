//! Windows physical disk rates via the native PDH English counter API.
//! No elevation, shell, driver installation or registry changes.
use super::BlockDevice;
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::ptr;

type Handle = *mut c_void;
const DOUBLE: u32 = 0x200;
const MORE_DATA: u32 = 0x800007d2;

#[repr(C)]
struct Value {
    status: u32,
    number: f64,
}

#[repr(C)]
struct Item {
    name: *const u16,
    value: Value,
}

#[link(name = "pdh")]
extern "system" {
    fn PdhOpenQueryW(source: *const u16, user: usize, query: *mut Handle) -> u32;
    fn PdhAddEnglishCounterW(
        query: Handle,
        path: *const u16,
        user: usize,
        counter: *mut Handle,
    ) -> u32;
    fn PdhCollectQueryData(query: Handle) -> u32;
    fn PdhGetFormattedCounterArrayW(
        counter: Handle,
        format: u32,
        size: *mut u32,
        count: *mut u32,
        items: *mut Item,
    ) -> u32;
    fn PdhCloseQuery(query: Handle) -> u32;
}

struct Query {
    handle: Handle,
    counters: [Handle; 5],
    primed: bool,
}

impl Drop for Query {
    fn drop(&mut self) {
        // SAFETY: this query owns the handle returned by PdhOpenQueryW.
        unsafe { PdhCloseQuery(self.handle) };
    }
}

impl Query {
    fn open() -> Option<Self> {
        let mut handle = ptr::null_mut();
        // SAFETY: null source selects live data; output points to writable storage.
        if unsafe { PdhOpenQueryW(ptr::null(), 0, &mut handle) } != 0 {
            return None;
        }
        let mut query = Self {
            handle,
            counters: [ptr::null_mut(); 5],
            primed: false,
        };
        for (index, name) in [
            "Disk Read Bytes/sec",
            "Disk Write Bytes/sec",
            "Disk Reads/sec",
            "Disk Writes/sec",
            "% Idle Time",
        ]
        .iter()
        .enumerate()
        {
            let path: Vec<u16> = format!(r"\PhysicalDisk(*)\{name}")
                .encode_utf16()
                .chain(Some(0))
                .collect();
            // SAFETY: valid query, terminated path and writable counter output.
            let status = unsafe {
                PdhAddEnglishCounterW(handle, path.as_ptr(), 0, &mut query.counters[index])
            };
            if status != 0 {
                query.counters[index] = ptr::null_mut();
            }
        }
        if query.counters.iter().all(|counter| counter.is_null()) {
            return None;
        }
        Some(query)
    }
}

fn values(counter: Handle) -> BTreeMap<String, f64> {
    let mut result = BTreeMap::new();
    if counter.is_null() {
        return result;
    }
    let mut size = 0;
    let mut count = 0;
    // SAFETY: size query with null output buffer is supported by PDH.
    let status = unsafe {
        PdhGetFormattedCounterArrayW(counter, DOUBLE, &mut size, &mut count, ptr::null_mut())
    };
    if status != MORE_DATA || size == 0 || size > 4 * 1024 * 1024 {
        return result;
    }
    // Allocate aligned storage for the returned array and its UTF-16 names.
    let mut buffer = vec![0u64; (size as usize).div_ceil(8)];
    let items = buffer.as_mut_ptr().cast::<Item>();
    // SAFETY: buffer is aligned and at least size bytes long.
    if unsafe { PdhGetFormattedCounterArrayW(counter, DOUBLE, &mut size, &mut count, items) } != 0 {
        return result;
    }
    let bytes = buffer.len() * 8;
    if count as usize > bytes / std::mem::size_of::<Item>() {
        return result;
    }
    // SAFETY: PDH succeeded and the array count fits the allocated buffer.
    for item in unsafe { std::slice::from_raw_parts(items, count as usize) } {
        if item.value.status > 1 || !item.value.number.is_finite() || item.value.number < 0.0 {
            continue;
        }
        let start = buffer.as_ptr() as usize;
        let address = item.name as usize;
        if address < start || address >= start + bytes || address % 2 != 0 {
            continue;
        }
        let limit = (start + bytes - address) / 2;
        // SAFETY: name points into the live buffer; length is bounded by its end.
        let units = unsafe { std::slice::from_raw_parts(item.name, limit) };
        let Some(end) = units.iter().position(|unit| *unit == 0) else {
            continue;
        };
        let name = String::from_utf16_lossy(&units[..end]);
        if !name.is_empty() && name != "_Total" {
            result.insert(name, item.value.number);
        }
    }
    result
}

#[derive(Default)]
pub(super) struct Collector {
    query: Option<Query>,
}

impl Collector {
    pub(super) fn sample(&mut self) -> Vec<BlockDevice> {
        if self.query.is_none() {
            self.query = Query::open();
        }
        let Some(query) = self.query.as_mut() else {
            return Vec::new();
        };
        // SAFETY: query owns a valid PDH handle.
        if unsafe { PdhCollectQueryData(query.handle) } != 0 {
            self.query = None;
            return Vec::new();
        }
        if !query.primed {
            query.primed = true;
            return Vec::new();
        }
        let maps = query.counters.map(values);
        let names: std::collections::BTreeSet<_> = maps.iter().flat_map(|map| map.keys()).collect();
        names
            .into_iter()
            .map(|name| BlockDevice {
                name: name.clone(),
                model: None,
                rotational: None,
                device_kind: None,
                removable: None,
                transport: None,
                capacity_bytes: None,
                logical_sector_bytes: None,
                physical_sector_bytes: None,
                read_ops_per_second: maps[2].get(name).copied(),
                write_ops_per_second: maps[3].get(name).copied(),
                in_flight: None,
                read_bytes: None,
                written_bytes: None,
                read_bytes_per_second: maps[0].get(name).copied(),
                write_bytes_per_second: maps[1].get(name).copied(),
                busy_percent: maps[4].get(name).map(|idle| 100.0 - idle.min(100.0)),
            })
            .collect()
    }
}
