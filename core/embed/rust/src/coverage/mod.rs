/// Off-heap data structure for collecting code coverage data.
use heapless::index_map::{Entry, FnvIndexMap};
use spin::RwLock;

use crate::micropython::error::Error;
use crate::micropython::list::List;
use crate::micropython::macros::{obj_fn_0, obj_fn_2, obj_module};
use crate::micropython::module::Module;
use crate::micropython::obj::Obj;
use crate::micropython::qstr::Qstr;
use crate::micropython::util;

struct Key {
    file: Qstr,
    line: u16,
}

impl TryFrom<&Key> for Obj {
    type Error = Error;

    fn try_from(val: &Key) -> Result<Self, Self::Error> {
        (Obj::from(val.file), Obj::from(val.line)).try_into()
    }
}

impl core::hash::Hash for Key {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.file.hash(state);
        self.line.hash(state);
    }
}

impl core::cmp::PartialEq for Key {
    fn eq(&self, other: &Key) -> bool {
        self.file == other.file && self.line == other.line
    }
}

impl core::cmp::Eq for Key {}

// heapless index maps support at most 2^16 entries. Split the coverage
// buffer across maps to retain space for up to 2^20 distinct source lines.
const SHARD_COUNT: usize = 16;
const LINES_PER_SHARD: usize = 1 << 16;
type CoverageShard = FnvIndexMap<Key, u64, LINES_PER_SHARD>;

static COVERAGE_DATA: RwLock<[CoverageShard; SHARD_COUNT]> =
    RwLock::new([const { CoverageShard::new() }; SHARD_COUNT]);

struct Item<'a>((&'a Key, &'a u64));

impl<'a> TryFrom<Item<'a>> for Obj {
    type Error = Error;

    fn try_from(item: Item<'a>) -> Result<Self, Self::Error> {
        let (key, &value) = item.0;
        let key: Obj = key.try_into()?;
        let value: Obj = value.try_into()?;
        (key, value).try_into()
    }
}

extern "C" fn py_add(file: Obj, line: Obj) -> Obj {
    let block = || {
        let key = Key {
            file: file.try_into()?,
            line: line.try_into()?,
        };
        // Consecutive lines in one file are spread evenly across the maps.
        let shard = usize::from(key.line ^ key.file.to_u16()) % SHARD_COUNT;
        match COVERAGE_DATA.write()[shard].entry(key) {
            Entry::Occupied(e) => {
                *e.into_mut() += 1;
            }
            Entry::Vacant(e) => {
                e.insert(1)
                    .map_err(|_| Error::RuntimeError(c"COVERAGE_DATA is too small"))?;
            }
        };
        Ok(Obj::const_none())
    };
    unsafe { util::try_or_raise(block) }
}

extern "C" fn py_get() -> Obj {
    let block = || {
        let list = {
            let data = COVERAGE_DATA.read();
            let mut list = List::with_capacity(data.iter().map(|shard| shard.len()).sum())?;
            for entry in data.iter().flat_map(|shard| shard.iter()) {
                list.append(Item(entry).try_into()?)?;
            }
            list
        };
        Ok(list.leak().into())
    };
    unsafe { util::try_or_raise(block) }
}

#[no_mangle]
#[rustfmt::skip]
pub static mp_module_coveragedata: Module = obj_module! {
    Qstr::MP_QSTR___name__ => Qstr::MP_QSTR_coveragedata.to_obj(),

    /// mock:global

    /// def add(file: str, line: int) -> None:
    ///     """
    ///     Mark file line as covered.
    ///     """
    Qstr::MP_QSTR_add => obj_fn_2!(py_add).as_obj(),

    /// def get() -> list[tuple[str, int]]:
    ///     """
    ///     Return a list of all covered file lines.
    ///     """
    Qstr::MP_QSTR_get => obj_fn_0!(py_get).as_obj(),
};
