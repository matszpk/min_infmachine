//! ## MIN INF MACHINE:
//! 
//! MinInfMachine - Minimalistic infinite machine with reduced interface. It is infinite machine
//! with random access memory.
//!
//! ### Basics description.
//! 
//! MinInfMachine is extended infinite machine (like Turing machine) with random access memory.
//! The machine model contains memory address memory, temporary buffer
//! (temp buffer) memory, main memory, memory address position, temp buffer position,
//! internal state and function return.
//! Memory address and temp buffer are memory with sequential access.
//! Temp buffer is only name doesn't mean that memory is temporary.
//! Main memory is memory with random access.
//! Memory address position and temp buffer position are position of corresponding memories.
//! Internal state and function return points to transition table entry. Function return (func_ret)
//! returnd value by previous instruction in previous cycle.
//!
//! All memories contains bits and bits are cell of that memories. Position in sequential
//! memory points to cell of that memory and memory address points to bit of main memory.
//! Default initial value of any element of machine is zero.
//!
//! MinInfMachine transition table contains main entries that are pair of two entries.
//! First entry for func_ret=0 and second for func_ret=1. Entry contains next internal state
//! and function (instruction) to execute. In this implementation transition table divided
//! into two parts: entries for func_ret=0 and entries for func_ret=1.
//! Index is internal state and number of possible internal states should be power of two.
//!
//! MinInfMachine works in following cycle:
//! 1. Load next internal state and function from transtion table using internal state and
//! function return.
//! 2. Store next internal state to current internal state.
//! 3. Execute function (instruction).
//! 4. Store result from function (instruction) to function return.
//!
//! ### Details
//!
//! Terms:
//! * memory - main memory of machine.
//! * mem_address - memory address that used to address memory. It infinite sequential memory.
//! * temp_buffer - extra infinite sequential memory.
//! * machine function - in other words it is machine instruction. It make in current step.
//! * func_return - func_ret - function (instruction) return that returned by previous step.
//!
//! rev_mem_address - reverse memory addressing: it doesn't change behaviour of machine.
//! It changes organization of main memory in real computer memory
//! (it reverses memory address bits).
//!
//! Main memory contains 1-bit cells and addressed by flat model.
//! Memory is infinite.
//! Memory address is infinite.
//! Temp buffer is temporary buffer that simplify operations on memory address avoiding
//! conflicts while replaced memory address by other. Temp buffer is infinite.
//! Machine interface:
//! * Input: [STATE, FUNC_RETURN]
//! * Output: [STATE, FUNC]
//!
//! * STATE - internal state.
//! * FUNC_RETURN - 1-bit returned value by function (func_ret). Initial value is zero.
//! * FUNC - 4-bit. Function (instruction) - it is opcode of function (instruction).
//!
//! ### Implemented functions (instructions)
//!
//! List of implemented functions (instructions) in form: opcode - description.
//!
//! Memory operations:
//!   * 1 - memory read. Reads main memory cell from current memory address.
//!   * 2 and 3 - memory read and write. Reads cell from main memory and write 0 or 1
//!     to cell from main memory. Reads and write to main memory cell in current memory address.
//!     If opcode is 2 then write 0 to memory cell, otherwise write 1.
//!   * 5 - memory address read. Reads memory address cell from current memory address position.
//!   * 6 and 7 - memory address read and write. Reads cell from memory address and write 0 or 1
//!     to cell from memory address. Reads and write to memory address cell in current
//!     memory address position. If opcode is 6 then write 0 to memory cell, otherwise write 1.
//!   * 9 - temp buffer read. Read temp buffer cell from current temp buffer position.
//!   * 10 and 11 - temp buffer read and write. Reads cell from temp buffer and write 0 or 1
//!     to cell from temp buffer. Reads and write to temp buffer cell in current
//!     temp buffer position. If opcode is 10 then write 0 to memory cell, otherwise write 1.
//!
//! Memory operations returns value of read cell.
//!
//! Movements:
//!   * 0 - move forward position of memory address.
//!       Returns read memory address cell from previous position.
//!   * 4 - move backward position of memory address.
//!       Returns 1 if movement done, otherwise returns 0.
//!   * 8 - move forward position of temp buffer.
//!       Returns read temp buffer cell from previous position.
//!   * 12 - move backward position of temp buffer.
//!        Returns 1 if movement done, otherwise returns 0.
//!
//!   Movement functions returns 1 if movement done, otherwise returns 0.
//!
//! Special function:
//!   * 15 - stop machine.
//!
//! Additional:
//!   * 14 - create fork (higher order logic). It returns 0 for parent machine, 1 for child machine.
//!   (that function is not implemented).

// Proposal of binary file:
// Binary file of machine. Format:
// CIRCUIT,STATE,FUNC_RETURN,MEM_ADDRESS_POS,TEMP_BUFFER_POS,MEM_ADDRESS,TEMP_BUFFER,MEMORY
// CIRCUIT foramt:
//   CLENBITS - arbitrary-length number - maximal number of bits in wire index and length.
//   INPUT_LEN - input length
//   GATE_NUM - number of gates
//   GATES - sequence of gates:
//     [FUNC,ARG0,ARG1] - FUNC - 2-bit function field, ARGx - argument (wire index)
//   OUTPUTS - sequence of outputs [input_len + 3]:
//     [OUT,N] - OUT - wire index, N - bit - specify negation.
// STATE - bits of state
// FUNC_RETURN - 1 bit - last function return before execution.
// MEM_ADDRESS_POS - arbitrary number
// TEMP_BUFFER_POS - arbitrary number
// MEM_ADDRESS - arbitrary number (data)
// TEMP_BUFFER - arbitrary number (data)
// MEMORY - raw data
// Arbitrary precision integer number format:
// [1,...LEN,....,1,LENLENLEN,1,LENLEN,1,LEN,0,DATA]
// 1 or 0 - 1 bit - if zero then start data of number.
// LENLENLEN - length of length of length in 4-bit packs minus 2
// LENLEN - length of length in 4-bit packs minus 2
// LEN - length of data in 4-bit packs minus 2
// If LEN...LEN or DATA is first then length of that field is 1 4-bit pack.
// Example: 0x123456789abcdef01234:
// [1,0000,1,0010,0001,0,0100,0011,0010,0001,0000,1111,1110,1101,1100,1011,1010,1001,1000,
//  0111,0110,0101,0100,0011,0010,0001]
// or simple arbitrary precision integer number format:
// [BITS0,END0,BITS1,END1,....]
// BITSx - data 4-bit pack, ENDx - end marker if 1 then end.
//
// Loading arbitrary to temp buffer: use movable counter algorithm to speedup loading
// increasing counter (it can be neighbours and no many movements needed).

use gate_calc_log_bits::*;
pub use gatesim;
use gatesim::Circuit;

pub use either;
use either::Either;

pub use toml;

use serde::de::{DeserializeOwned, MapAccess, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use std::collections::{BTreeMap, HashMap};
use std::fmt::Debug;
use std::marker::PhantomData;
use std::str::FromStr;

/// Length of memory chunk length in 32-bit words
pub const MEM_CHUNK_WORD_LEN: u32 = 16;
/// Length of memory chunk length in bits.
pub const MEM_CHUNK_LEN: u32 = MEM_CHUNK_WORD_LEN * 32;
/// Memory chunk
pub type MemChunk = [u32; MEM_CHUNK_WORD_LEN as usize];
/// Memory chunk mask
pub const MEM_CHUNK_MASK: u32 = MEM_CHUNK_LEN - 1;

/// Error type.
#[derive(thiserror::Error, Debug)]
pub enum MinInfMachineError {
    /// Innvalid circuit input length. It must be state_len+1.
    #[error("Invalid circuit input length")]
    InvalidCIrcuitInputLength,
    /// Innvalid circuit output length. It must be state_len+4.
    #[error("Invalid circuit output length")]
    InvalidCIrcuitOutputLength,
}

/// Main machine structure
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MinInfMachine<T>
where
    T: Clone + Copy + FromStr + Debug + Default + PartialOrd + Ord + std::ops::Add<Output = T>,
    T: From<u8>,
    usize: TryFrom<T>,
    <usize as TryFrom<T>>::Error: Debug,
    T: TryFrom<usize>,
    <T as TryFrom<usize>>::Error: Debug,
    <T as FromStr>::Err: Debug,
{
    #[serde(default)]
    rev_mem_address: bool,
    trans_func: Either<Circuit<T>, Vec<u64>>,
    state: Vec<bool>,
    /// Function return.
    pub func_return: bool,
    /// Mem_address position.
    pub mem_address_pos: u64,
    /// Temp_buffer position.
    pub temp_buffer_pos: u64,
    pub mem_address: Vec<u32>,
    pub temp_buffer: Vec<u32>,
    /// main memory in hashmap of hashmap of chunks.
    #[serde(serialize_with = "memory_map_serialize")]
    #[serde(deserialize_with = "memory_map_deserialize")]
    memory: HashMap<Vec<u32>, HashMap<[u32; 2], MemChunk>>,
    pub stop: bool,
    /// Number of cycles executed.
    #[serde(skip)]
    pub cycle_no: u128,
}

fn memory_map_serialize<S>(
    t: &HashMap<Vec<u32>, HashMap<[u32; 2], MemChunk>>,
    ser: S,
) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    let memmap =
        BTreeMap::<String, BTreeMap<String, MemChunk>>::from_iter(t.into_iter().map(|(k, v)| {
            let ksv = k
                .into_iter()
                .map(|x| format!("{:08x}", x))
                .collect::<Vec<_>>();
            let ks = ksv.join(",");
            let map = BTreeMap::<String, MemChunk>::from_iter(v.into_iter().map(|(k, v)| {
                let ks = format!("{:08x},{:08x}", k[0], k[1]);
                (ks, v.clone())
            }));
            (ks, map)
        }));
    let mut map = ser.serialize_map(Some(memmap.len()))?;
    for (k, v) in memmap {
        map.serialize_entry(&k, &v)?;
    }
    map.end()
}

struct MapVisitor<K, V> {
    marker: PhantomData<fn() -> BTreeMap<K, V>>,
}

impl<K, V> MapVisitor<K, V> {
    fn new() -> Self {
        Self {
            marker: PhantomData,
        }
    }
}

impl<'de, K, V> Visitor<'de> for MapVisitor<K, V>
where
    K: Deserialize<'de> + Eq + Ord,
    V: Deserialize<'de>,
{
    type Value = BTreeMap<K, V>;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("a map")
    }

    fn visit_map<M>(self, mut access: M) -> Result<Self::Value, M::Error>
    where
        M: MapAccess<'de>,
    {
        let mut map = BTreeMap::new();

        while let Some((k, v)) = access.next_entry()? {
            map.insert(k, v);
        }

        Ok(map)
    }
}

use serde::de::Error;

fn memory_map_deserialize<'de, D>(
    de: D,
) -> Result<HashMap<Vec<u32>, HashMap<[u32; 2], MemChunk>>, D::Error>
where
    D: Deserializer<'de>,
{
    let smap = de.deserialize_map(MapVisitor::<String, BTreeMap<String, MemChunk>>::new())?;
    Ok(smap
        .into_iter()
        .map(|(k, v)| {
            let mut k = if !k.is_empty() {
                k.split(',')
                    .map(|x| u32::from_str_radix(x, 16))
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|_| D::Error::custom("bad key"))?
            } else {
                vec![]
            };
            shrink_bitvec(&mut k);
            let vmap = v
                .into_iter()
                .map(|(k, v)| {
                    let k: [u32; 2] = k
                        .split(',')
                        .map(|x| u32::from_str_radix(x, 16))
                        .collect::<Result<Vec<_>, _>>()
                        .map_err(|_| D::Error::custom("bad key in inner"))?
                        .try_into()
                        .map_err(|_| D::Error::custom("key in inner is have bad length"))?;
                    if (k[0] & MEM_CHUNK_MASK) != 0 {
                        return Err(D::Error::custom("unaligned key"));
                    }
                    Ok((k, v))
                })
                .collect::<Result<HashMap<_, _>, _>>()?;
            Ok((k, vmap))
        })
        .collect::<Result<HashMap<_, _>, _>>()?)
}

// special reverse of mem_address: [reverse(mem_address[0..mem_address_len-1]),1]
fn reverse_mem_address(data: &Vec<u32>) -> Vec<u32> {
    if !data.is_empty() {
        let data_len = data.len();
        let mut real_len = None;
        for i in (0..data_len).rev() {
            if data[i] != 0 {
                real_len = Some(i + 1);
                break;
            }
        }
        if let Some(data_len) = real_len {
            let unused_bits = data[data_len - 1].leading_zeros();
            let (unused_bits, data_len) = if unused_bits < 31 {
                (unused_bits + 1, data_len)
            } else if data_len > 1 {
                (0, data_len - 1)
            } else {
                return vec![1];
            };
            let mut new_data = vec![0; data_len];
            if unused_bits == 0 {
                for (i, v) in data[0..data_len].into_iter().rev().enumerate() {
                    new_data[i] = v.reverse_bits();
                }
                new_data.push(1);
                new_data
            } else {
                new_data[0] = data[data_len - 1].reverse_bits() >> unused_bits;
                for (i, v) in data[0..data_len - 1].into_iter().rev().enumerate() {
                    let rev_data = v.reverse_bits();
                    new_data[i + 1] = rev_data >> unused_bits;
                    new_data[i] |= rev_data << (32 - unused_bits);
                }
                new_data[data_len - 1] |= 1 << (32 - unused_bits);
                new_data
            }
        } else {
            // if still empty mem_address
            vec![]
        }
    } else {
        vec![]
    }
}

// read bit from bitvector.
fn read_bitvec_bit(data: &Vec<u32>, pos: u64) -> bool {
    let cur_word: usize = (pos >> 5).try_into().unwrap();
    let cur_bit = pos & 31;
    if cur_word < data.len() {
        ((data[cur_word] >> cur_bit) & 1) != 0
    } else {
        false
    }
}

// read and write bit from bitvector.
pub fn read_write_bitvec_bit(data: &mut Vec<u32>, pos: u64, value: bool) -> bool {
    let cur_word: usize = (pos >> 5).try_into().unwrap();
    let cur_bit = pos & 31;
    if cur_word >= data.len() && !value {
        // if beyond set bits and value is zero then do nothing
        return false;
    }
    if cur_word >= data.len() + 5 {
        data.resize(cur_word + 1, 0);
    } else {
        while cur_word >= data.len() {
            data.push(0);
        }
    }
    let out = ((data[cur_word] >> cur_bit) & 1) != 0;
    data[cur_word] = (data[cur_word] & !(1 << cur_bit)) | (u32::from(value) << cur_bit);
    out
}

// shrink bitvector by removing last zeroes.
fn shrink_bitvec(data: &mut Vec<u32>) {
    if let Some(pos) = data.iter().rev().position(|x| *x != 0) {
        let last_pos = data.len() - 1 - pos;
        data.truncate(last_pos + 1);
    } else {
        data.clear();
    }
}

fn get_mem_address_keys(mem_address: &[u32]) -> (&[u32], [u32; 2], u32) {
    if mem_address.len() >= 2 {
        (
            &mem_address[2..],
            [mem_address[0] & !MEM_CHUNK_MASK, mem_address[1]],
            mem_address[0] & MEM_CHUNK_MASK,
        )
    } else {
        let p = mem_address.get(0).copied().unwrap_or_default();
        (
            &mem_address[0..0],
            [p & !MEM_CHUNK_MASK, 0],
            p & MEM_CHUNK_MASK,
        )
    }
}

impl<T> MinInfMachine<T>
where
    T: Clone + Copy + FromStr + Debug + Default + PartialOrd + Ord + std::ops::Add<Output = T>,
    T: From<u8>,
    usize: TryFrom<T>,
    <usize as TryFrom<T>>::Error: Debug,
    T: TryFrom<usize>,
    <T as TryFrom<usize>>::Error: Debug,
    <T as FromStr>::Err: Debug,
{
    /// Creates new machine from transition circuit.
    pub fn new(circuit: Circuit<T>) -> Result<Self, MinInfMachineError> {
        let input_len = usize::try_from(circuit.input_len()).unwrap();
        let output_len = circuit.outputs().len();
        if input_len < 1 {
            return Err(MinInfMachineError::InvalidCIrcuitInputLength);
        }
        if input_len + 3 != output_len {
            return Err(MinInfMachineError::InvalidCIrcuitOutputLength);
        }
        let state_len = input_len - 1;
        Ok(Self {
            rev_mem_address: false,
            trans_func: Either::Left(circuit),
            state: vec![false; state_len],
            func_return: false,
            mem_address_pos: 0,
            temp_buffer_pos: 0,
            mem_address: vec![],
            temp_buffer: vec![],
            memory: HashMap::new(),
            stop: false,
            cycle_no: 0,
        })
    }

    /// Creates new machine from transition table.
    pub fn new_with_table(table: Vec<u64>) -> Result<Self, MinInfMachineError> {
        let input_len = calc_log_bits(table.len());
        let state_len = input_len - 1;
        Ok(Self {
            rev_mem_address: false,
            trans_func: Either::Right(table),
            state: vec![false; state_len],
            func_return: false,
            mem_address_pos: 0,
            temp_buffer_pos: 0,
            mem_address: vec![],
            temp_buffer: vec![],
            memory: HashMap::new(),
            stop: false,
            cycle_no: 0,
        })
    }

    /// Creates new machine from transition circuit with reversed memory addressing.
    pub fn new_with_rev_mem_address(
        circuit: Circuit<T>,
        rev_mem_address: bool,
    ) -> Result<Self, MinInfMachineError> {
        let input_len = usize::try_from(circuit.input_len()).unwrap();
        let output_len = circuit.outputs().len();
        if input_len < 1 {
            return Err(MinInfMachineError::InvalidCIrcuitInputLength);
        }
        if input_len + 3 != output_len {
            return Err(MinInfMachineError::InvalidCIrcuitOutputLength);
        }
        let state_len = input_len - 1;
        Ok(Self {
            rev_mem_address,
            trans_func: Either::Left(circuit),
            state: vec![false; state_len],
            func_return: false,
            mem_address_pos: 0,
            temp_buffer_pos: 0,
            mem_address: vec![],
            temp_buffer: vec![],
            memory: HashMap::new(),
            stop: false,
            cycle_no: 0,
        })
    }

    /// Creates new machine from transition table with reversed memory addressing.
    pub fn new_with_table_with_rev_mem_address(
        table: Vec<u64>,
        rev_mem_address: bool,
    ) -> Result<Self, MinInfMachineError> {
        let input_len = calc_log_bits(table.len());
        let state_len = input_len - 1;
        Ok(Self {
            rev_mem_address,
            trans_func: Either::Right(table),
            state: vec![false; state_len],
            func_return: false,
            mem_address_pos: 0,
            temp_buffer_pos: 0,
            mem_address: vec![],
            temp_buffer: vec![],
            memory: HashMap::new(),
            stop: false,
            cycle_no: 0,
        })
    }

    /// Toggles reverse of memory addressing.
    pub fn toggle_rev_mem_address(&mut self) {
        let old_mem_address = self.mem_address.clone();
        let old_mem =
            HashMap::<Vec<u32>, HashMap<[u32; 2], MemChunk>>::from_iter(self.memory.drain());
        let old_rev_mem_address = self.rev_mem_address;
        self.rev_mem_address = true;
        for (addr, chunk) in old_mem
            .iter()
            .map(move |(bk, big_chunk)| {
                big_chunk.iter().map(move |(k, chunk)| {
                    let mut addr = vec![k[0], k[1]];
                    addr.extend(bk);
                    (addr, chunk)
                })
            })
            .flatten()
        {
            let mut mem_addr = addr.clone();
            for i in 0..MEM_CHUNK_LEN {
                mem_addr[0] = (mem_addr[0] & !MEM_CHUNK_MASK) | i;
                self.mem_address = mem_addr.clone();
                let isz = i as usize;
                if ((chunk[isz >> 5] >> (isz & 31)) & 1) != 0 {
                    self.read_write_mem_bit(true);
                }
            }
        }
        self.mem_address = old_mem_address;
        self.rev_mem_address = !old_rev_mem_address;
    }

    /// Reads mem_address bit in current position.
    pub fn read_mem_address_bit(&self) -> bool {
        read_bitvec_bit(&self.mem_address, self.mem_address_pos)
    }

    fn shrink_memory_address(&mut self) {
        shrink_bitvec(&mut self.mem_address);
    }

    /// Reads and writes mem_address bit in current position.
    pub fn read_write_mem_address_bit(&mut self, value: bool) -> bool {
        read_write_bitvec_bit(&mut self.mem_address, self.mem_address_pos, value)
    }

    /// Reads temp_buffer bit in current position.
    pub fn read_temp_buffer_bit(&self) -> bool {
        read_bitvec_bit(&self.temp_buffer, self.temp_buffer_pos)
    }

    /// Reads and writes temp_buffer bit in current position.
    pub fn read_write_temp_buffer_bit(&mut self, value: bool) -> bool {
        read_write_bitvec_bit(&mut self.temp_buffer, self.temp_buffer_pos, value)
    }

    #[inline]
    fn get_mem_address_keys_mem_op(&self) -> (Vec<u32>, [u32; 2], u32) {
        if self.rev_mem_address {
            let new_ma = reverse_mem_address(&self.mem_address);
            let (chunk_addr, small_addr, bitpos) = get_mem_address_keys(&new_ma);
            (chunk_addr.to_vec(), small_addr, bitpos)
        } else {
            let (chunk_addr, small_addr, bitpos) = get_mem_address_keys(&self.mem_address);
            (chunk_addr.to_vec(), small_addr, bitpos)
        }
    }

    /// Reads main memory bit in current mem_address.
    pub fn read_mem_bit(&mut self) -> bool {
        self.shrink_memory_address();
        let (chunk_addr, small_addr, bitpos) = self.get_mem_address_keys_mem_op();
        if let Some(bigchunk) = self.memory.get(&chunk_addr) {
            if let Some(chunk) = bigchunk.get(&small_addr) {
                ((chunk[(bitpos >> 5) as usize] >> (bitpos & 31)) & 1) != 0
            } else {
                false
            }
        } else {
            false
        }
    }

    /// Reads and writes main memory bit in current mem_address.
    pub fn read_write_mem_bit(&mut self, value: bool) -> bool {
        self.shrink_memory_address();
        let (chunk_addr, small_addr, bitpos) = self.get_mem_address_keys_mem_op();
        let chunk_addr = chunk_addr.to_vec();
        if let Some(bigchunk) = self.memory.get_mut(&chunk_addr) {
            if let Some(chunk) = bigchunk.get_mut(&small_addr) {
                let wp = (bitpos >> 5) as usize;
                let bp = bitpos & 31;
                let out = ((chunk[wp] >> bp) & 1) != 0;
                chunk[wp] = (chunk[wp] & !(1 << bp)) | (u32::from(value) << bp);
                out
            } else {
                let mut chunk = MemChunk::default();
                let wp = (bitpos >> 5) as usize;
                let bp = bitpos & 31;
                chunk[wp] = (chunk[wp] & !(1 << bp)) | (u32::from(value) << bp);
                bigchunk.insert(small_addr, chunk);
                false
            }
        } else {
            let mut bigchunk = HashMap::new();
            let mut chunk = MemChunk::default();
            let wp = (bitpos >> 5) as usize;
            let bp = bitpos & 31;
            chunk[wp] = (chunk[wp] & !(1 << bp)) | (u32::from(value) << bp);
            bigchunk.insert(small_addr, chunk);
            self.memory.insert(chunk_addr, bigchunk);
            false
        }
    }

    /// Initializes state (internal state) of machine including mem_address and temp_buffer.
    pub fn init_state(&mut self) {
        self.mem_address_pos = 0;
        self.mem_address.clear();
        self.temp_buffer_pos = 0;
        self.temp_buffer.clear();
        self.func_return = false;
        self.stop = false;
        self.cycle_no = 0;
        self.state.fill(false);
    }

    /// Initializes whole machine including memories and state.
    pub fn init(&mut self) {
        self.init_state();
        self.memory.clear();
    }

    /// Initializes main memory.
    pub fn init_memory(&mut self) {
        self.memory.clear();
    }

    /// Returns true if machine stopped.
    pub fn stopped(&self) -> bool {
        self.stop
    }

    /// Returns transition function.
    pub fn trans_func(&self) -> Either<&Circuit<T>, &Vec<u64>> {
        self.trans_func.as_ref()
    }

    /// Returns transition circuit if defined.
    pub fn trans_circuit(&self) -> Option<&Circuit<T>> {
        self.trans_func.as_ref().left()
    }

    /// Returns transition table if defined.
    pub fn trans_table(&self) -> Option<&Vec<u64>> {
        self.trans_func.as_ref().right()
    }

    /// Sets transition circuit and new state.
    pub fn set_trans_circuit_and_state(&mut self, circuit: &Circuit<T>, new_state: &[bool]) {
        assert_eq!(
            new_state.len() + 1,
            usize::try_from(circuit.input_len()).unwrap()
        );
        assert_eq!(new_state.len() + 4, circuit.outputs().len());
        self.trans_func = Either::Left(circuit.clone());
        self.state = new_state.to_vec();
    }

    /// Sets transition tabloe and new state.
    pub fn set_trans_table(&mut self, table: &[u64], new_state: &[bool]) {
        assert_eq!(table.len(), (1 << (new_state.len() + 1)));
        self.trans_func = Either::Right(table.to_vec());
        self.state = new_state.to_vec();
    }

    /// Sets transition circuit and new state.
    pub fn set_trans_circuit_and_state_u64(&mut self, circuit: &Circuit<T>, new_state: u64) {
        let input_len = usize::try_from(circuit.input_len()).unwrap();
        assert!(input_len > 0);
        let state_len = input_len - 1;
        assert_eq!(state_len + 4, circuit.outputs().len());
        self.trans_func = Either::Left(circuit.clone());
        self.state = vec![false; state_len];
        self.set_state_u64(new_state);
    }

    /// Sets transition tabloe and new state.
    pub fn set_trans_table_u64(&mut self, table: &[u64], new_state: u64) {
        let table_len_bits = calc_log_bits(table.len());
        assert_eq!(1usize << table_len_bits, table.len());
        assert!(table_len_bits > 0);
        let state_len = table_len_bits - 1;
        self.trans_func = Either::Right(table.to_vec());
        self.state = vec![false; state_len];
        self.set_state_u64(new_state);
    }

    /// Returns state.
    pub fn state(&self) -> &[bool] {
        &self.state
    }
    /// Sets state.
    pub fn set_state(&mut self, new_state: &[bool]) {
        assert_eq!(new_state.len(), self.state.len());
        self.state.copy_from_slice(new_state);
    }

    /// Returns state.
    pub fn state_u64(&self) -> u64 {
        assert!(self.state.len() <= 64);
        self.state
            .iter()
            .enumerate()
            .fold(0u64, |a, (b, x)| a | (u64::from(*x) << b))
    }
    /// Sets state.
    pub fn set_state_u64(&mut self, v: u64) {
        assert!(self.state.len() <= 64);
        for b in 0..self.state.len() {
            self.state[b] = ((v >> b) & 1) != 0;
        }
    }

    /// Returns if reversed memory addressing enabled.
    pub fn rev_mem_address(&self) -> bool {
        self.rev_mem_address
    }

    /// Reads main memory. Start and end must be aligned to 32-bit word.
    pub fn read_memory(&self, mut start: Vec<u32>, mut end: Vec<u32>) -> Vec<u32> {
        assert_eq!(start.get(0).copied().unwrap_or_default() & 31, 0);
        assert_eq!(end.get(0).copied().unwrap_or_default() & 31, 0);
        shrink_bitvec(&mut start);
        shrink_bitvec(&mut end);
        let mut out = vec![];
        while start != end {
            // read
            let (chunk_addr, small_addr, bitpos) = get_mem_address_keys(&start);
            if let Some(bigchunk) = self.memory.get(chunk_addr) {
                if let Some(chunk) = bigchunk.get(&small_addr) {
                    out.push(chunk[(bitpos >> 5) as usize])
                } else {
                    out.push(0)
                }
            } else {
                out.push(0)
            }
            // increase start
            if start.is_empty() {
                start.push(0);
            }
            let (new_start, o) = start[0].overflowing_add(32);
            start[0] = new_start;
            if o {
                let mut add_new = true;
                for v in start[1..].iter_mut() {
                    let (new_v, o) = v.overflowing_add(1);
                    *v = new_v;
                    if !o {
                        add_new = false;
                        break;
                    }
                }
                if add_new {
                    start.push(1);
                }
            }
        }
        out
    }

    /// Writes main memory. Start must be aligned to 32-bit word.
    pub fn write_memory(&mut self, mut start: Vec<u32>, input: &[u32]) {
        assert_eq!(start.get(0).copied().unwrap_or_default() & 31, 0);
        shrink_bitvec(&mut start);
        for v in input {
            // read
            let (chunk_addr, small_addr, bitpos) = get_mem_address_keys(&start);
            let chunk_addr = chunk_addr.to_vec();
            if let Some(bigchunk) = self.memory.get_mut(&chunk_addr) {
                if let Some(chunk) = bigchunk.get_mut(&small_addr) {
                    let wp = (bitpos >> 5) as usize;
                    chunk[wp] = *v;
                } else {
                    let mut chunk = MemChunk::default();
                    let wp = (bitpos >> 5) as usize;
                    chunk[wp] = *v;
                    bigchunk.insert(small_addr, chunk);
                }
            } else {
                let mut bigchunk = HashMap::new();
                let mut chunk = MemChunk::default();
                let wp = (bitpos >> 5) as usize;
                chunk[wp] = *v;
                bigchunk.insert(small_addr, chunk);
                self.memory.insert(chunk_addr, bigchunk);
            }
            // increase start
            if start.is_empty() {
                start.push(0);
            }
            let (new_start, o) = start[0].overflowing_add(32);
            start[0] = new_start;
            if o {
                let mut add_new = true;
                for v in start[1..].iter_mut() {
                    let (new_v, o) = v.overflowing_add(1);
                    *v = new_v;
                    if !o {
                        add_new = false;
                        break;
                    }
                }
                if add_new {
                    start.push(1);
                }
            }
        }
    }

    /// Returns main memory chunks.
    pub fn memory_chunks(&self) -> impl Iterator<Item = (Vec<u32>, &MemChunk)> {
        self.memory
            .iter()
            .map(move |(bk, big_chunk)| {
                big_chunk.iter().map(move |(k, chunk)| {
                    let mut addr = vec![k[0], k[1]];
                    addr.extend(bk);
                    (addr, chunk)
                })
            })
            .flatten()
    }

    /// Executes machine by single cycle.
    pub fn execute_cycle(&mut self) {
        match &self.trans_func {
            Either::Left(circuit) => {
                assert_eq!(
                    usize::try_from(circuit.input_len()).unwrap(),
                    self.state.len() + 1
                );
            }
            Either::Right(table) => {
                assert_eq!(calc_log_bits(table.len()), self.state.len() + 1);
            }
        }
        if self.stop {
            return;
        }
        let input = {
            let mut input = self.state.clone();
            input.push(self.func_return);
            input
        };
        let output = match &self.trans_func {
            Either::Left(circuit) => circuit.eval(input),
            Either::Right(table) => {
                let idx = input
                    .into_iter()
                    .enumerate()
                    .fold(0usize, |a, (i, b)| a | (usize::from(b) << i));
                let out = table[idx];
                (0..self.state.len() + 4)
                    .map(|i| ((out >> i) & 1) != 0)
                    .collect::<Vec<_>>()
            }
        };
        let state_len = self.state.len();
        self.state.copy_from_slice(&output[0..state_len]);
        let func = u8::from(output[state_len])
            | (u8::from(output[state_len + 1]) << 1)
            | (u8::from(output[state_len + 2]) << 2)
            | (u8::from(output[state_len + 3]) << 3);
        self.func_return = match func {
            0 => {
                let out = self.read_mem_address_bit();
                self.mem_address_pos = self.mem_address_pos.checked_add(1).unwrap();
                out
            }
            4 => {
                if self.mem_address_pos > 0 {
                    self.mem_address_pos -= 1;
                    true
                } else {
                    false
                }
            }
            8 => {
                let out = self.read_temp_buffer_bit();
                self.temp_buffer_pos = self.temp_buffer_pos.checked_add(1).unwrap();
                out
            }
            12 => {
                if self.temp_buffer_pos > 0 {
                    self.temp_buffer_pos -= 1;
                    true
                } else {
                    false
                }
            }
            1 => self.read_mem_bit(),
            2 | 3 => self.read_write_mem_bit((func & 1) != 0),
            5 => self.read_mem_address_bit(),
            6 | 7 => self.read_write_mem_address_bit((func & 1) != 0),
            9 => self.read_temp_buffer_bit(),
            10 | 11 => self.read_write_temp_buffer_bit((func & 1) != 0),
            13 | 14 | 15 => {
                // STOP
                self.stop = true;
                false
            }
            _ => {
                panic!("Unexpected!");
            }
        };
        self.cycle_no += 1;
    }

    /// Executes machine by given number of cycles.
    pub fn execute_cycles(&mut self, cycles: u64) -> u128 {
        for _ in 0..cycles {
            if self.stop {
                break;
            }
            self.execute_cycle();
        }
        self.cycle_no
    }

    /// Execute machine to stop.
    pub fn execute(&mut self) -> u128 {
        while !self.stop {
            self.execute_cycle();
        }
        self.cycle_no
    }

    // if predicate returns true then break execution
    // returns (number of cycles, true if stopped by predicate)

    /// Executes machine until predicate returns true.
    pub fn execute_with_predicate<P>(&mut self, mut p: P) -> (u128, bool)
    where
        P: FnMut(&Self) -> bool,
    {
        let mut pret = false;
        while !self.stop {
            self.execute_cycle();
            if p(self) {
                pret = true;
                break;
            }
        }
        (self.cycle_no, pret)
    }

    // if predicate returns true then break execution
    // returns (number of cycles, true if stopped by predicate)

    /// Executes machine until predicate returns true by given number of cycles.
    pub fn execute_cycles_with_predicate<P>(&mut self, cycles: u64, mut p: P) -> (u128, bool)
    where
        P: FnMut(&Self) -> bool,
    {
        let mut pret = false;
        for _ in 0..cycles {
            if self.stop {
                break;
            }
            self.execute_cycle();
            if p(self) {
                pret = true;
                break;
            }
        }
        (self.cycle_no, pret)
    }
}

impl<T> MinInfMachine<T>
where
    T: Clone + Copy + FromStr + Debug + Default + PartialOrd + Ord + std::ops::Add<Output = T>,
    T: From<u8> + Serialize + DeserializeOwned,
    usize: TryFrom<T>,
    <usize as TryFrom<T>>::Error: Debug,
    T: TryFrom<usize>,
    <T as TryFrom<usize>>::Error: Debug,
    <T as FromStr>::Err: Debug,
{
    /// Converts machine to TOML format.
    pub fn to_toml(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }

    // Converts machine from TOML format in string.
    pub fn from_toml(s: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_bitvec() {
        assert_eq!(read_bitvec_bit(&vec![0x11223344, 0xbcdac66], 6), true);
        assert_eq!(read_bitvec_bit(&vec![0x11223344, 0xbcdac66], 7), false);
        assert_eq!(read_bitvec_bit(&vec![0x11223344, 0xbcdac76], 40), false);
        assert_eq!(read_bitvec_bit(&vec![0x11223344, 0xbcdac76], 42), true);
        assert_eq!(read_bitvec_bit(&vec![0x11223344, 0xbcdac76], 80), false);
        assert_eq!(read_bitvec_bit(&vec![0x11223344, 0xbcdac76], 83), false);
    }

    fn read_write_bitvec_bit_helper(mut data: Vec<u32>, pos: u64, value: bool) -> (Vec<u32>, bool) {
        let out = read_write_bitvec_bit(&mut data, pos, value);
        (data, out)
    }

    #[test]
    fn test_read_write_bitvec() {
        assert_eq!(
            read_write_bitvec_bit_helper(vec![0x11223344, 0xbcdac66], 6, true),
            (vec![0x11223344, 0xbcdac66], true)
        );
        assert_eq!(
            read_write_bitvec_bit_helper(vec![0x11223344, 0xbcdac66], 6, false),
            (vec![0x11223304, 0xbcdac66], true)
        );
        assert_eq!(
            read_write_bitvec_bit_helper(vec![0x11223344, 0xbcdac66], 40, false),
            (vec![0x11223344, 0xbcdac66], false)
        );
        assert_eq!(
            read_write_bitvec_bit_helper(vec![0x11223344, 0xbcdac66], 40, true),
            (vec![0x11223344, 0xbcdad66], false)
        );
        assert_eq!(
            read_write_bitvec_bit_helper(vec![0x11223344, 0xbcdac66], 83, true),
            (vec![0x11223344, 0xbcdac66, 0x80000], false)
        );
        assert_eq!(
            read_write_bitvec_bit_helper(vec![0x11223344, 0xbcdac66], 83, false),
            (vec![0x11223344, 0xbcdac66], false)
        );
        assert_eq!(
            read_write_bitvec_bit_helper(vec![0x11223344, 0xbcdac66], 97, true),
            (vec![0x11223344, 0xbcdac66, 0, 2], false)
        );
        assert_eq!(
            read_write_bitvec_bit_helper(vec![0x11223344, 0xbcdac66], 386, true),
            (
                vec![0x11223344, 0xbcdac66, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4],
                false
            )
        );
    }

    fn shrink_bitvec_helper(mut data: Vec<u32>) -> Vec<u32> {
        shrink_bitvec(&mut data);
        data
    }

    #[test]
    fn test_shrink_bitvec() {
        assert_eq!(shrink_bitvec_helper(vec![]), vec![]);
        assert_eq!(shrink_bitvec_helper(vec![0]), vec![]);
        assert_eq!(shrink_bitvec_helper(vec![0, 0, 0]), vec![]);
        assert_eq!(shrink_bitvec_helper(vec![1, 2, 0, 0, 0]), vec![1, 2]);
        assert_eq!(
            shrink_bitvec_helper(vec![1, 2, 0, 7, 0, 0, 0]),
            vec![1, 2, 0, 7]
        );
        assert_eq!(
            shrink_bitvec_helper(vec![1, 2, 0, 7, 0, 0, 9, 0, 0, 0]),
            vec![1, 2, 0, 7, 0, 0, 9]
        );
    }

    #[test]
    fn test_min_infmachine_mem_ops() {
        let circuit =
            Circuit::<u32>::new(1, [], [(0, false), (0, true), (0, false), (0, true)]).unwrap();
        let mut machine = MinInfMachine::new(circuit).unwrap();
        machine.mem_address = vec![0, 0];
        assert_eq!(machine.read_write_mem_bit(false), false);
        assert_eq!(machine.mem_address, vec![]); // test shrinking
        assert_eq!(machine.read_mem_bit(), false);
        assert_eq!(machine.read_write_mem_bit(true), false);
        assert_eq!(machine.read_mem_bit(), true);
        assert_eq!(machine.read_write_mem_bit(false), true);
        assert_eq!(machine.read_write_mem_bit(true), false);
        // new address
        machine.mem_address = vec![155];
        assert_eq!(machine.read_mem_bit(), false);
        assert_eq!(machine.read_write_mem_bit(true), false);
        assert_eq!(machine.read_mem_bit(), true);
        // new address
        machine.mem_address = vec![MEM_CHUNK_LEN + 275];
        assert_eq!(machine.read_mem_bit(), false);
        assert_eq!(machine.read_write_mem_bit(true), false);
        assert_eq!(machine.read_mem_bit(), true);
        // new address
        machine.mem_address = vec![10 * MEM_CHUNK_LEN + 311];
        assert_eq!(machine.read_mem_bit(), false);
        assert_eq!(machine.read_write_mem_bit(true), false);
        assert_eq!(machine.read_mem_bit(), true);
        // new address
        machine.mem_address = vec![88 * MEM_CHUNK_LEN + 311, 61567, 881];
        assert_eq!(machine.read_mem_bit(), false);
        assert_eq!(machine.read_write_mem_bit(true), false);
        assert_eq!(machine.read_mem_bit(), true);
        // new address
        machine.mem_address = vec![91 * MEM_CHUNK_LEN + 232, 161007, 881, 0];
        assert_eq!(machine.read_mem_bit(), false);
        assert_eq!(machine.read_write_mem_bit(true), false);
        assert_eq!(machine.read_mem_bit(), true);
        machine.mem_address = vec![91 * MEM_CHUNK_LEN + 50, 161007, 881, 0];
        assert_eq!(machine.read_mem_bit(), false);
        assert_eq!(machine.read_write_mem_bit(true), false);
        assert_eq!(machine.read_mem_bit(), true);
        // new address
        machine.mem_address = vec![565 * MEM_CHUNK_LEN + 458, 61567, 881, 0, 997];
        assert_eq!(machine.read_mem_bit(), false);
        assert_eq!(machine.read_write_mem_bit(true), false);
        assert_eq!(machine.read_mem_bit(), true);
        let mut mem_map = machine
            .memory
            .clone()
            .into_iter()
            .map(|(k, m)| {
                let mut map = m.into_iter().collect::<Vec<_>>();
                map.sort();
                (k.clone(), map)
            })
            .collect::<Vec<_>>();
        mem_map.sort();
        assert_eq!(
            mem_map,
            vec![
                (
                    Vec::<u32>::new(),
                    vec![
                        (
                            [0, 0],
                            [1u32, 0, 0, 0, 1 << 27, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
                        ),
                        (
                            [512, 0],
                            [0, 0, 0, 0, 0, 0, 0, 0, 1 << 19, 0, 0, 0, 0, 0, 0, 0]
                        ),
                        (
                            [5120, 0],
                            [0, 0, 0, 0, 0, 0, 0, 0, 0, 1 << 23, 0, 0, 0, 0, 0, 0]
                        ),
                    ]
                ),
                (
                    vec![881],
                    vec![
                        (
                            [88 * MEM_CHUNK_LEN, 61567],
                            [0, 0, 0, 0, 0, 0, 0, 0, 0, 1 << 23, 0, 0, 0, 0, 0, 0]
                        ),
                        (
                            [91 * MEM_CHUNK_LEN, 161007],
                            [0, 1 << 18, 0, 0, 0, 0, 0, 1 << 8, 0, 0, 0, 0, 0, 0, 0, 0]
                        ),
                    ]
                ),
                (
                    vec![881, 0, 997],
                    vec![(
                        [565 * MEM_CHUNK_LEN, 61567],
                        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1024, 0]
                    )]
                )
            ]
        );
        // test memory_chunks
        let mut mem_chunks = machine
            .memory_chunks()
            .map(|(k, ch)| (k.clone(), *ch))
            .collect::<Vec<_>>();
        mem_chunks.sort_by_key(|(k, _)| k.clone());
        assert_eq!(
            vec![
                (
                    vec![0, 0],
                    [1u32, 0, 0, 0, 1 << 27, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
                ),
                (
                    vec![512, 0],
                    [0, 0, 0, 0, 0, 0, 0, 0, 1 << 19, 0, 0, 0, 0, 0, 0, 0]
                ),
                (
                    vec![5120, 0],
                    [0, 0, 0, 0, 0, 0, 0, 0, 0, 1 << 23, 0, 0, 0, 0, 0, 0]
                ),
                (
                    vec![88 * MEM_CHUNK_LEN, 61567, 881],
                    [0, 0, 0, 0, 0, 0, 0, 0, 0, 1 << 23, 0, 0, 0, 0, 0, 0]
                ),
                (
                    vec![91 * MEM_CHUNK_LEN, 161007, 881],
                    [0, 1 << 18, 0, 0, 0, 0, 0, 1 << 8, 0, 0, 0, 0, 0, 0, 0, 0]
                ),
                (
                    vec![565 * MEM_CHUNK_LEN, 61567, 881, 0, 997],
                    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1024, 0]
                ),
            ],
            mem_chunks
        );
    }

    #[test]
    fn test_min_infmachine_mem_ops_rev_mem_address() {
        let circuit =
            Circuit::<u32>::new(1, [], [(0, false), (0, true), (0, false), (0, true)]).unwrap();
        let mut machine = MinInfMachine::new_with_rev_mem_address(circuit, true).unwrap();
        machine.mem_address = vec![0, 0];
        assert_eq!(machine.read_write_mem_bit(false), false);
        assert_eq!(machine.mem_address, vec![]); // test shrinking
        assert_eq!(machine.read_mem_bit(), false);
        assert_eq!(machine.read_write_mem_bit(true), false);
        assert_eq!(machine.read_mem_bit(), true);
        assert_eq!(machine.read_write_mem_bit(false), true);
        assert_eq!(machine.read_write_mem_bit(true), false);
        // new address
        machine.mem_address = vec![155];
        assert_eq!(machine.read_mem_bit(), false);
        assert_eq!(machine.read_write_mem_bit(true), false);
        assert_eq!(machine.read_mem_bit(), true);
        // new address
        machine.mem_address = vec![MEM_CHUNK_LEN + 275];
        assert_eq!(machine.read_mem_bit(), false);
        assert_eq!(machine.read_write_mem_bit(true), false);
        assert_eq!(machine.read_mem_bit(), true);
        // new address
        machine.mem_address = vec![10 * MEM_CHUNK_LEN + 311];
        assert_eq!(machine.read_mem_bit(), false);
        assert_eq!(machine.read_write_mem_bit(true), false);
        assert_eq!(machine.read_mem_bit(), true);
        // new address
        machine.mem_address = vec![88 * MEM_CHUNK_LEN + 311, 61567, 881];
        assert_eq!(machine.read_mem_bit(), false);
        assert_eq!(machine.read_write_mem_bit(true), false);
        assert_eq!(machine.read_mem_bit(), true);
        // new address
        machine.mem_address = vec![91 * MEM_CHUNK_LEN + 232, 161007, 881, 0];
        assert_eq!(machine.read_mem_bit(), false);
        assert_eq!(machine.read_write_mem_bit(true), false);
        assert_eq!(machine.read_mem_bit(), true);
        machine.mem_address = vec![91 * MEM_CHUNK_LEN + 50, 161007, 881, 0];
        assert_eq!(machine.read_mem_bit(), false);
        assert_eq!(machine.read_write_mem_bit(true), false);
        assert_eq!(machine.read_mem_bit(), true);
        // new address
        machine.mem_address = vec![565 * MEM_CHUNK_LEN + 458, 61567, 881, 0, 997];
        assert_eq!(machine.read_mem_bit(), false);
        assert_eq!(machine.read_write_mem_bit(true), false);
        assert_eq!(machine.read_mem_bit(), true);
        // only first tests
        let circuit =
            Circuit::<u32>::new(1, [], [(0, false), (0, true), (0, false), (0, true)]).unwrap();
        let mut machine = MinInfMachine::new_with_rev_mem_address(circuit, true).unwrap();
        machine.mem_address = vec![0, 0];
        assert_eq!(machine.read_write_mem_bit(false), false);
        assert_eq!(machine.mem_address, vec![]); // test shrinking
        assert_eq!(machine.read_mem_bit(), false);
        assert_eq!(machine.read_write_mem_bit(true), false);
        assert_eq!(machine.read_mem_bit(), true);
        assert_eq!(machine.read_write_mem_bit(false), true);
        assert_eq!(machine.read_write_mem_bit(true), false);
        // new address
        machine.mem_address = vec![155];
        assert_eq!(machine.read_mem_bit(), false);
        assert_eq!(machine.read_write_mem_bit(true), false);
        assert_eq!(machine.read_mem_bit(), true);
        let mut mem_map = machine
            .memory
            .clone()
            .into_iter()
            .map(|(k, m)| {
                let mut map = m.into_iter().collect::<Vec<_>>();
                map.sort();
                (k.clone(), map)
            })
            .collect::<Vec<_>>();
        mem_map.sort();
        assert_eq!(
            mem_map,
            vec![(
                Vec::<u32>::new(),
                vec![(
                    [0, 0],
                    [1u32, 0, 0, 0, 0, 0, 0, 1 << 12, 0, 0, 0, 0, 0, 0, 0, 0]
                )]
            ),]
        );
    }

    #[test]
    fn test_min_infmachine_toggle_rev_mem_address() {
        let circuit =
            Circuit::<u32>::new(1, [], [(0, false), (0, true), (0, false), (0, true)]).unwrap();
        let mut machine = MinInfMachine::new_with_rev_mem_address(circuit, false).unwrap();
        machine.mem_address = vec![0, 0];
        assert_eq!(machine.read_write_mem_bit(false), false);
        assert_eq!(machine.mem_address, vec![]); // test shrinking
        assert_eq!(machine.read_mem_bit(), false);
        assert_eq!(machine.read_write_mem_bit(true), false);
        assert_eq!(machine.read_mem_bit(), true);
        assert_eq!(machine.read_write_mem_bit(false), true);
        assert_eq!(machine.read_write_mem_bit(true), false);
        // new address
        machine.mem_address = vec![155];
        assert_eq!(machine.read_mem_bit(), false);
        assert_eq!(machine.read_write_mem_bit(true), false);
        assert_eq!(machine.read_mem_bit(), true);
        let old_machine = machine.clone();
        machine.toggle_rev_mem_address();
        let mut mem_map = machine
            .memory
            .clone()
            .into_iter()
            .map(|(k, m)| {
                let mut map = m.into_iter().collect::<Vec<_>>();
                map.sort();
                (k.clone(), map)
            })
            .collect::<Vec<_>>();
        mem_map.sort();
        assert_eq!(machine.rev_mem_address, true);
        assert_eq!(
            mem_map,
            vec![(
                Vec::<u32>::new(),
                vec![(
                    [0, 0],
                    [1u32, 0, 0, 0, 0, 0, 0, 1 << 12, 0, 0, 0, 0, 0, 0, 0, 0]
                )]
            ),]
        );
        machine.toggle_rev_mem_address();
        let mut mem_map = machine
            .memory
            .clone()
            .into_iter()
            .map(|(k, m)| {
                let mut map = m.into_iter().collect::<Vec<_>>();
                map.sort();
                (k.clone(), map)
            })
            .collect::<Vec<_>>();
        mem_map.sort();
        assert_eq!(machine.rev_mem_address, false);
        assert_eq!(
            mem_map,
            vec![(
                Vec::<u32>::new(),
                vec![(
                    [0, 0],
                    [1u32, 0, 0, 0, 1 << 27, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
                )]
            ),]
        );
        assert_eq!(machine, old_machine);
    }

    #[test]
    fn test_min_infmachine_execute_cycle() {
        let mut machine = MinInfMachine {
            rev_mem_address: false,
            trans_func: Either::Left(
                Circuit::<u32>::new(1, [], [(0, false), (0, false), (0, false), (0, false)])
                    .unwrap(),
            ),
            state: vec![],
            func_return: false,
            mem_address_pos: 0,
            temp_buffer_pos: 0,
            mem_address: vec![],
            temp_buffer: vec![],
            memory: HashMap::new(),
            stop: false,
            cycle_no: 0,
        };
        machine.execute_cycle();
        assert_eq!(machine.func_return, false);
        assert_eq!(machine.mem_address_pos, 1);
        // next test - function 4
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Left(
            Circuit::<u32>::new(1, [], [(0, false), (0, false), (0, true), (0, false)]).unwrap(),
        );
        machine.execute_cycle();
        assert_eq!(machine.func_return, true);
        assert_eq!(machine.mem_address_pos, 0);
        // next test - function 4
        machine.func_return = false; // reset func return
        machine.execute_cycle();
        assert_eq!(machine.func_return, false);
        assert_eq!(machine.mem_address_pos, 0);
        // next test - function 8
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Left(
            Circuit::<u32>::new(1, [], [(0, false), (0, false), (0, false), (0, true)]).unwrap(),
        );
        machine.execute_cycle();
        assert_eq!(machine.func_return, false);
        assert_eq!(machine.mem_address_pos, 0);
        assert_eq!(machine.temp_buffer_pos, 1);
        // next test - function 12
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Left(
            Circuit::<u32>::new(1, [], [(0, false), (0, false), (0, true), (0, true)]).unwrap(),
        );
        machine.execute_cycle();
        assert_eq!(machine.func_return, true);
        assert_eq!(machine.mem_address_pos, 0);
        assert_eq!(machine.temp_buffer_pos, 0);
        // next test - function 12
        machine.func_return = false; // reset func return
        machine.execute_cycle();
        assert_eq!(machine.func_return, false);
        assert_eq!(machine.mem_address_pos, 0);
        assert_eq!(machine.temp_buffer_pos, 0);

        // mem_address operations
        // read mem_address
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Left(
            Circuit::<u32>::new(1, [], [(0, true), (0, false), (0, true), (0, false)]).unwrap(),
        );
        machine.mem_address_pos = 5;
        machine.mem_address = vec![32];
        machine.execute_cycle();
        assert_eq!(machine.func_return, true);
        machine.func_return = false; // reset func return
        machine.mem_address_pos = 4;
        machine.execute_cycle();
        assert_eq!(machine.func_return, false);
        // read write 0 mem_address
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Left(
            Circuit::<u32>::new(1, [], [(0, false), (0, true), (0, true), (0, false)]).unwrap(),
        );
        machine.mem_address_pos = 5;
        machine.execute_cycle();
        assert_eq!(machine.func_return, true);
        assert_eq!(machine.mem_address, vec![0]);
        // read write 1 mem_address
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Left(
            Circuit::<u32>::new(1, [], [(0, true), (0, true), (0, true), (0, false)]).unwrap(),
        );
        machine.mem_address_pos = 6;
        machine.execute_cycle();
        assert_eq!(machine.func_return, false);
        assert_eq!(machine.mem_address, vec![64]);

        // temp buffer operations
        // read temp_buffer
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Left(
            Circuit::<u32>::new(1, [], [(0, true), (0, false), (0, false), (0, true)]).unwrap(),
        );
        machine.temp_buffer_pos = 5;
        machine.temp_buffer = vec![32];
        machine.execute_cycle();
        assert_eq!(machine.func_return, true);
        machine.func_return = false; // reset func return
        machine.temp_buffer_pos = 4;
        machine.execute_cycle();
        assert_eq!(machine.func_return, false);
        // read write 0 temp_buffer
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Left(
            Circuit::<u32>::new(1, [], [(0, false), (0, true), (0, false), (0, true)]).unwrap(),
        );
        machine.temp_buffer_pos = 5;
        machine.execute_cycle();
        assert_eq!(machine.func_return, true);
        assert_eq!(machine.temp_buffer, vec![0]);
        // read write 1 temp_buffer
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Left(
            Circuit::<u32>::new(1, [], [(0, true), (0, true), (0, false), (0, true)]).unwrap(),
        );
        machine.temp_buffer_pos = 6;
        machine.execute_cycle();
        assert_eq!(machine.func_return, false);
        assert_eq!(machine.temp_buffer, vec![64]);

        // mem operations
        // read memory
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Left(
            Circuit::<u32>::new(1, [], [(0, true), (0, false), (0, false), (0, false)]).unwrap(),
        );
        machine.mem_address = vec![3 * MEM_CHUNK_LEN + 178];
        machine.read_write_mem_bit(true);
        machine.execute_cycle();
        assert_eq!(machine.func_return, true);
        // read memory
        machine.func_return = false; // reset func return
        machine.mem_address = vec![3 * MEM_CHUNK_LEN + 177];
        machine.execute_cycle();
        assert_eq!(machine.func_return, false);
        // read write memory
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Left(
            Circuit::<u32>::new(1, [], [(0, false), (0, true), (0, false), (0, false)]).unwrap(),
        );
        machine.mem_address = vec![3 * MEM_CHUNK_LEN + 178];
        machine.execute_cycle();
        assert_eq!(machine.func_return, true);
        assert_eq!(machine.read_mem_bit(), false);
        // read write memory
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Left(
            Circuit::<u32>::new(1, [], [(0, true), (0, true), (0, false), (0, false)]).unwrap(),
        );
        machine.mem_address = vec![3 * MEM_CHUNK_LEN + 178];
        machine.execute_cycle();
        assert_eq!(machine.func_return, false);
        assert_eq!(machine.read_mem_bit(), true);
        // stop
        machine.func_return = false; // reset func return
        machine.stop = false;
        machine.trans_func = Either::Left(
            Circuit::<u32>::new(1, [], [(0, true), (0, false), (0, true), (0, true)]).unwrap(),
        );
        machine.execute_cycle();
        assert_eq!(machine.stop, true);
        // stop
        machine.func_return = false; // reset func return
        machine.stop = false;
        machine.trans_func = Either::Left(
            Circuit::<u32>::new(1, [], [(0, false), (0, true), (0, true), (0, true)]).unwrap(),
        );
        machine.execute_cycle();
        assert_eq!(machine.stop, true);
        // stop
        machine.func_return = false; // reset func return
        machine.stop = false;
        machine.trans_func = Either::Left(
            Circuit::<u32>::new(1, [], [(0, true), (0, true), (0, true), (0, true)]).unwrap(),
        );
        machine.execute_cycle();
        assert_eq!(machine.stop, true);
    }

    #[test]
    fn test_min_infmachine_execute_cycle_with_table() {
        let mut machine = MinInfMachine::<usize> {
            rev_mem_address: false,
            trans_func: Either::Right(vec![0, 0]),
            state: vec![],
            func_return: false,
            mem_address_pos: 0,
            temp_buffer_pos: 0,
            mem_address: vec![],
            temp_buffer: vec![],
            memory: HashMap::new(),
            stop: false,
            cycle_no: 0,
        };
        machine.execute_cycle();
        assert_eq!(machine.func_return, false);
        assert_eq!(machine.mem_address_pos, 1);
        // next test - function 4
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Right(vec![4, 4]);
        machine.execute_cycle();
        assert_eq!(machine.func_return, true);
        assert_eq!(machine.mem_address_pos, 0);
        // next test - function 4
        machine.func_return = false; // reset func return
        machine.execute_cycle();
        assert_eq!(machine.func_return, false);
        assert_eq!(machine.mem_address_pos, 0);
        // next test - function 8
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Right(vec![8, 8]);
        machine.execute_cycle();
        assert_eq!(machine.func_return, false);
        assert_eq!(machine.mem_address_pos, 0);
        assert_eq!(machine.temp_buffer_pos, 1);
        // next test - function 12
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Right(vec![12, 12]);
        machine.execute_cycle();
        assert_eq!(machine.func_return, true);
        assert_eq!(machine.mem_address_pos, 0);
        assert_eq!(machine.temp_buffer_pos, 0);
        // next test - function 12
        machine.func_return = false; // reset func return
        machine.execute_cycle();
        assert_eq!(machine.func_return, false);
        assert_eq!(machine.mem_address_pos, 0);
        assert_eq!(machine.temp_buffer_pos, 0);

        // mem_address operations
        // read mem_address
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Right(vec![5, 5]);
        machine.mem_address_pos = 5;
        machine.mem_address = vec![32];
        machine.execute_cycle();
        assert_eq!(machine.func_return, true);
        machine.func_return = false; // reset func return
        machine.mem_address_pos = 4;
        machine.execute_cycle();
        assert_eq!(machine.func_return, false);
        // read write 0 mem_address
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Right(vec![6, 6]);
        machine.mem_address_pos = 5;
        machine.execute_cycle();
        assert_eq!(machine.func_return, true);
        assert_eq!(machine.mem_address, vec![0]);
        // read write 1 mem_address
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Right(vec![7, 7]);
        machine.mem_address_pos = 6;
        machine.execute_cycle();
        assert_eq!(machine.func_return, false);
        assert_eq!(machine.mem_address, vec![64]);

        // temp buffer operations
        // read temp_buffer
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Right(vec![9, 9]);
        machine.temp_buffer_pos = 5;
        machine.temp_buffer = vec![32];
        machine.execute_cycle();
        assert_eq!(machine.func_return, true);
        machine.func_return = false; // reset func return
        machine.temp_buffer_pos = 4;
        machine.execute_cycle();
        assert_eq!(machine.func_return, false);
        // read write 0 temp_buffer
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Right(vec![10, 10]);
        machine.temp_buffer_pos = 5;
        machine.execute_cycle();
        assert_eq!(machine.func_return, true);
        assert_eq!(machine.temp_buffer, vec![0]);
        // read write 1 temp_buffer
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Right(vec![11, 11]);
        machine.temp_buffer_pos = 6;
        machine.execute_cycle();
        assert_eq!(machine.func_return, false);
        assert_eq!(machine.temp_buffer, vec![64]);

        // mem operations
        // read memory
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Right(vec![1, 1]);
        machine.mem_address = vec![3 * MEM_CHUNK_LEN + 178];
        machine.read_write_mem_bit(true);
        machine.execute_cycle();
        assert_eq!(machine.func_return, true);
        // read memory
        machine.func_return = false; // reset func return
        machine.mem_address = vec![3 * MEM_CHUNK_LEN + 177];
        machine.execute_cycle();
        assert_eq!(machine.func_return, false);
        // read write memory
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Right(vec![2, 2]);
        machine.mem_address = vec![3 * MEM_CHUNK_LEN + 178];
        machine.execute_cycle();
        assert_eq!(machine.func_return, true);
        assert_eq!(machine.read_mem_bit(), false);
        // read write memory
        machine.func_return = false; // reset func return
        machine.trans_func = Either::Right(vec![3, 3]);
        machine.mem_address = vec![3 * MEM_CHUNK_LEN + 178];
        machine.execute_cycle();
        assert_eq!(machine.func_return, false);
        assert_eq!(machine.read_mem_bit(), true);
        // stop
        machine.func_return = false; // reset func return
        machine.stop = false;
        machine.trans_func = Either::Right(vec![13, 13]);
        machine.execute_cycle();
        assert_eq!(machine.stop, true);
        // stop
        machine.func_return = false; // reset func return
        machine.stop = false;
        machine.trans_func = Either::Right(vec![14, 14]);
        machine.execute_cycle();
        assert_eq!(machine.stop, true);
        // stop
        machine.func_return = false; // reset func return
        machine.stop = false;
        machine.trans_func = Either::Right(vec![15, 15]);
        machine.execute_cycle();
        assert_eq!(machine.stop, true);
    }

    #[test]
    fn test_min_infmachine_execute_cycle_2() {
        let mut machine = MinInfMachine {
            rev_mem_address: false,
            trans_func: Either::Left(
                Circuit::<u32>::new(
                    4,
                    [],
                    [
                        (0, true),
                        (1, true),
                        (2, false),
                        (3, true),
                        (0, true),
                        (1, true),
                        (2, true),
                    ],
                )
                .unwrap(),
            ),
            state: vec![false, true, true],
            func_return: false,
            mem_address_pos: 0,
            temp_buffer_pos: 0,
            mem_address: vec![],
            temp_buffer: vec![],
            memory: HashMap::new(),
            stop: false,
            cycle_no: 0,
        };
        machine.execute_cycle();
        assert_eq!(machine.state, vec![true, false, true]);
    }

    #[test]
    fn test_min_infmachine_mem_ops_2() {
        let circuit =
            Circuit::<u32>::new(1, [], [(0, false), (0, true), (0, false), (0, true)]).unwrap();
        let mut machine = MinInfMachine::new(circuit).unwrap();
        assert_eq!(
            machine.read_memory(vec![234 << 5, 54, 66], vec![238 << 5, 54, 66]),
            vec![0; 4]
        );
        assert_eq!(
            machine.read_memory(
                vec![0xffffff00, u32::MAX, u32::MAX, 47],
                vec![10 << 5, 0, 0, 48]
            ),
            vec![0; 18]
        );
        // carry in address with at end of zeros
        assert_eq!(machine.read_memory(vec![0xffffffe0], vec![0, 1]), vec![0]);
        assert_eq!(
            machine.read_memory(vec![0xffffffe0, u32::MAX], vec![0, 0, 1]),
            vec![0]
        );
        machine.write_memory(
            vec![0xffffff00, u32::MAX, u32::MAX, 47],
            &((0..18).map(|x| 7 * x).collect::<Vec<_>>()),
        );
        assert_eq!(
            machine.read_memory(
                vec![0xffffff00, u32::MAX, u32::MAX, 47],
                vec![10 << 5, 0, 0, 48]
            ),
            (0..18).map(|x| 7 * x).collect::<Vec<_>>()
        );
        use std::iter::repeat;
        assert_eq!(
            machine.read_memory(
                vec![0xfffffe00, u32::MAX, u32::MAX, 47],
                vec![20 << 5, 0, 0, 48]
            ),
            (repeat(0).take(8).chain((0..18).map(|x| 7 * x)))
                .chain(repeat(0).take(10))
                .collect::<Vec<_>>()
        );
        machine.write_memory(
            vec![0, 0, 0, 48],
            &((8..18).map(|x| 9 * x).collect::<Vec<_>>()),
        );
        assert_eq!(
            machine.read_memory(
                vec![0xffffff00, u32::MAX, u32::MAX, 47],
                vec![10 << 5, 0, 0, 48]
            ),
            (0..18)
                .map(|x| if x >= 8 { 9 * x } else { 7 * x })
                .collect::<Vec<_>>()
        );
        // carry in address with at end of zeros
        machine.write_memory(vec![0xffffffe0], &[545]);
        assert_eq!(machine.read_memory(vec![0xffffffe0], vec![0, 1]), vec![545]);
        // carry in address
        machine.write_memory(vec![0xffffffe0, u32::MAX], &[1545]);
        assert_eq!(
            machine.read_memory(vec![0xffffffe0, u32::MAX], vec![0, 0, 1]),
            vec![1545]
        );
        let mut mem_map = machine
            .memory
            .clone()
            .into_iter()
            .map(|(k, m)| {
                let mut map = m.into_iter().collect::<Vec<_>>();
                map.sort();
                (k.clone(), map)
            })
            .collect::<Vec<_>>();
        mem_map.sort();
        assert_eq!(
            mem_map,
            vec![
                (
                    vec![],
                    vec![
                        (
                            [4294966784, 0],
                            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 545]
                        ),
                        (
                            [4294966784, u32::MAX],
                            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1545]
                        )
                    ]
                ),
                (
                    vec![0, 48],
                    vec![(
                        [0, 0],
                        [72, 81, 90, 99, 108, 117, 126, 135, 144, 153, 0, 0, 0, 0, 0, 0]
                    )]
                ),
                (
                    vec![u32::MAX, 47],
                    vec![(
                        [u32::MAX - MEM_CHUNK_LEN + 1, u32::MAX],
                        [0, 0, 0, 0, 0, 0, 0, 0, 0, 7, 14, 21, 28, 35, 42, 49]
                    )]
                ),
            ]
        );
    }

    #[test]
    fn test_min_infmachine_to_toml() {
        let circuit =
            Circuit::<u32>::new(1, [], [(0, false), (0, true), (0, false), (0, true)]).unwrap();
        let mut machine = MinInfMachine::new(circuit).unwrap();
        machine.write_memory(
            vec![0xffffff00, u32::MAX, u32::MAX, 47],
            &((0..18).map(|x| 7 * x).collect::<Vec<_>>()),
        );
        machine.mem_address = vec![1, 4, 5];
        machine.temp_buffer = vec![77, 555, 13341];
        machine.mem_address_pos = 34;
        machine.mem_address_pos = 77;
        assert_eq!(
            machine.to_toml().unwrap(),
            r##"rev_mem_address = false
state = []
func_return = false
mem_address_pos = 77
temp_buffer_pos = 0
mem_address = [
    1,
    4,
    5,
]
temp_buffer = [
    77,
    555,
    13341,
]
stop = false

[trans_func]
Left = """
    {
        0:0:1n:2:3n
    }(1)
"""

[memory."00000000,00000030"]
"00000000,00000000" = [
    56,
    63,
    70,
    77,
    84,
    91,
    98,
    105,
    112,
    119,
    0,
    0,
    0,
    0,
    0,
    0,
]

[memory."ffffffff,0000002f"]
"fffffe00,ffffffff" = [
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    7,
    14,
    21,
    28,
    35,
    42,
    49,
]
"##
            .to_string()
        );
        machine.rev_mem_address = true;
        assert_eq!(
            machine.to_toml().unwrap(),
            r##"rev_mem_address = true
state = []
func_return = false
mem_address_pos = 77
temp_buffer_pos = 0
mem_address = [
    1,
    4,
    5,
]
temp_buffer = [
    77,
    555,
    13341,
]
stop = false

[trans_func]
Left = """
    {
        0:0:1n:2:3n
    }(1)
"""

[memory."00000000,00000030"]
"00000000,00000000" = [
    56,
    63,
    70,
    77,
    84,
    91,
    98,
    105,
    112,
    119,
    0,
    0,
    0,
    0,
    0,
    0,
]

[memory."ffffffff,0000002f"]
"fffffe00,ffffffff" = [
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    7,
    14,
    21,
    28,
    35,
    42,
    49,
]
"##
            .to_string()
        );
    }

    #[test]
    fn test_min_infmachine_from_toml() {
        let machine = MinInfMachine::<u32>::from_toml(
            r##"state = []
func_return = false
mem_address_pos = 77
temp_buffer_pos = 0
mem_address = [
    1,
    4,
    5,
]
temp_buffer = [
    77,
    555,
    13341,
]
stop = false

[trans_func]
Left = """
    {
        0:0:1n:2:3n
    }(1)
"""

[memory."ffffffff,0000002f"]
"fffffe00,ffffffff" = [
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    7,
    14,
    21,
    28,
    35,
    42,
    49,
]

[memory."00000000,00000030"]
"00000000,00000000" = [
    56,
    63,
    70,
    77,
    84,
    91,
    98,
    105,
    112,
    119,
    0,
    0,
    0,
    0,
    0,
    0,
]"##,
        )
        .unwrap();
        let circuit =
            Circuit::<u32>::new(1, [], [(0, false), (0, true), (0, false), (0, true)]).unwrap();
        let mut exp_machine = MinInfMachine::new(circuit).unwrap();
        exp_machine.write_memory(
            vec![0xffffff00, u32::MAX, u32::MAX, 47],
            &((0..18).map(|x| 7 * x).collect::<Vec<_>>()),
        );
        exp_machine.mem_address = vec![1, 4, 5];
        exp_machine.temp_buffer = vec![77, 555, 13341];
        exp_machine.mem_address_pos = 34;
        exp_machine.mem_address_pos = 77;
        assert_eq!(exp_machine, machine);
        // next machine
        let machine = MinInfMachine::<u32>::from_toml(
            r##"state = []
func_return = false
mem_address_pos = 77
temp_buffer_pos = 0
mem_address = [
    1,
    4,
    5,
]
temp_buffer = [
    77,
    555,
    13341,
]
stop = false

[trans_func]
Left = """
    {
        0:0:1n:2:3n
    }(1)
"""

[memory."0000ffff"]
"fffffe00,ffffffff" = [
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    7,
    14,
    21,
    28,
    35,
    42,
    49,
]

[memory."00010000"]
"00000000,00000000" = [
    56,
    63,
    70,
    77,
    84,
    91,
    98,
    105,
    112,
    119,
    0,
    0,
    0,
    0,
    0,
    0,
]"##,
        )
        .unwrap();
        let circuit =
            Circuit::<u32>::new(1, [], [(0, false), (0, true), (0, false), (0, true)]).unwrap();
        let mut exp_machine = MinInfMachine::new(circuit).unwrap();
        exp_machine.write_memory(
            vec![0xffffff00, u32::MAX, 0xffff],
            &((0..18).map(|x| 7 * x).collect::<Vec<_>>()),
        );
        exp_machine.mem_address = vec![1, 4, 5];
        exp_machine.temp_buffer = vec![77, 555, 13341];
        exp_machine.mem_address_pos = 34;
        exp_machine.mem_address_pos = 77;
        assert_eq!(exp_machine, machine);
        // next machine with empty big_chunk memory
        let machine = MinInfMachine::<u32>::from_toml(
            r##"state = []
func_return = false
mem_address_pos = 77
temp_buffer_pos = 0
mem_address = [
    1,
    4,
    5,
]
temp_buffer = [
    77,
    555,
    13341,
]
stop = false

[trans_func]
Left = """
    {
        0:0:1n:2:3n
    }(1)
"""

[memory.""]
"00000200,00000000" = [
    0,
    0,
    0,
    0,
    1,
    2,
    3,
    4,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
]"##,
        )
        .unwrap();
        let circuit =
            Circuit::<u32>::new(1, [], [(0, false), (0, true), (0, false), (0, true)]).unwrap();
        let mut exp_machine = MinInfMachine::new(circuit).unwrap();
        exp_machine.write_memory(vec![0x280], &((1..5).map(|x| x).collect::<Vec<_>>()));
        exp_machine.mem_address = vec![1, 4, 5];
        exp_machine.temp_buffer = vec![77, 555, 13341];
        exp_machine.mem_address_pos = 34;
        exp_machine.mem_address_pos = 77;
        assert_eq!(exp_machine, machine);
    }

    #[test]
    fn test_reverse_mem_address() {
        assert_eq!(reverse_mem_address(&vec![]), vec![]);
        assert_eq!(reverse_mem_address(&vec![0]), vec![]);
        assert_eq!(reverse_mem_address(&vec![0, 0]), vec![]);
        assert_eq!(reverse_mem_address(&vec![0, 0, 0]), vec![]);
        assert_eq!(reverse_mem_address(&vec![1]), vec![0b1]);
        assert_eq!(reverse_mem_address(&vec![1, 0]), vec![0b1]);
        assert_eq!(reverse_mem_address(&vec![1, 0, 0, 0]), vec![0b1]);
        assert_eq!(reverse_mem_address(&vec![0b10]), vec![0b10]);
        assert_eq!(reverse_mem_address(&vec![0b11]), vec![0b11]);
        assert_eq!(reverse_mem_address(&vec![0b110]), vec![0b101]);
        assert_eq!(reverse_mem_address(&vec![0b110, 0, 0, 0]), vec![0b101]);
        assert_eq!(reverse_mem_address(&vec![0b100000000]), vec![0b100000000]);
        assert_eq!(reverse_mem_address(&vec![0b101110010]), vec![0b101001110]);
        assert_eq!(
            reverse_mem_address(&vec![0b11101010110011011000000110110110]),
            vec![0b10110110110000001101100110101011]
        );
        assert_eq!(
            reverse_mem_address(&vec![0b11101010110011011000000110110110, 0, 0, 0]),
            vec![0b10110110110000001101100110101011]
        );
        assert_eq!(
            reverse_mem_address(&vec![0b11101010110011011000000110110110, 1]),
            vec![0b01101101100000011011001101010111, 1]
        );
        assert_eq!(
            reverse_mem_address(&vec![0b11101010110011011000000110110110, 1, 0, 0]),
            vec![0b01101101100000011011001101010111, 1]
        );
        assert_eq!(
            reverse_mem_address(&vec![0b11101010010101011000100100011101, 0b1111000110100]),
            vec![0b011010101001010111001011000111, 0b1101110001001]
        );
        assert_eq!(
            reverse_mem_address(&vec![
                0b11101010010101011000100100011101,
                0b1111000110100,
                0,
                0
            ]),
            vec![0b011010101001010111001011000111, 0b1101110001001]
        );
        assert_eq!(
            reverse_mem_address(&vec![
                0b10111001111110010101010101010001,
                0b11011111001111111000111001001110
            ]),
            vec![
                0b10111001001110001111111001111101,
                0b11000101010101010100111111001110
            ]
        );
        assert_eq!(
            reverse_mem_address(&vec![
                0b10111001111110010101010101010001,
                0b11011111001111111000111001001110,
                0,
                0,
                0
            ]),
            vec![
                0b10111001001110001111111001111101,
                0b11000101010101010100111111001110
            ]
        );
        assert_eq!(
            reverse_mem_address(&vec![
                0b10111001111110010101010101010001,
                0b11011111001111111000111001001110,
                1
            ]),
            vec![
                0b1110010011100011111110011111011,
                0b10001010101010101001111110011101,
                1
            ]
        );
        assert_eq!(
            reverse_mem_address(&vec![
                0b10111001111110010101010101010001,
                0b11011111001111111000111001001110,
                1,
                0,
                0
            ]),
            vec![
                0b1110010011100011111110011111011,
                0b10001010101010101001111110011101,
                1
            ]
        );
        assert_eq!(
            reverse_mem_address(&vec![
                2058949108, 576902155, 3410411037, 2283857559, 4155015787, 3515014647, 1
            ]),
            vec![4022026635, 3594589679, 3915842577, 3095225043, 3492496964, 797482334, 1]
        );
        assert_eq!(
            reverse_mem_address(&vec![
                1301309802, 3428811320, 2582796762, 1571748516, 4050960980, 30526102
            ]),
            vec![2406044555, 3123331886, 2569363317, 861641295, 2988196346, 22451721]
        );
    }

    #[test]
    fn test_state_u128() {
        let mut machine =
            MinInfMachine::<usize>::new_with_table((0..512).collect::<Vec<_>>()).unwrap();
        machine.set_state(&[false, true, false, true, true, false, false, false]);
        assert_eq!(26, machine.state_u64());
        machine.set_state(&[true, true, false, true, true, false, true, false]);
        assert_eq!(91, machine.state_u64());
        machine.set_state_u64(178);
        assert_eq!(178, machine.state_u64());
        machine.set_state_u64(35);
        assert_eq!(35, machine.state_u64());
        machine.set_trans_table_u64(&(0..1024).collect::<Vec<_>>(), 319);
        assert_eq!(319, machine.state_u64());
    }
}
