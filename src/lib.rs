// MIN INF MACHINE:
// MINIMALISTIC MACHINE WITH RADICALLY REDUCED MEMORY INTERFACE.
//
// Model:
// Main memory contains 1-bit cells and addressed flat model.
// Memory is infinite.
// Memory address is infinite.
// Temp buffer is temporary buffer that simplify operations on memory address avoiding
// conflicts while replaced memory address by other. Temp buffer is infinite.
// Machine interface:
// Input: [STATE, FUNC_RETURN]
// Output: [STATE, FUNC]
//
// STATE - internal state
// FUNC_RETURN - 1-bit returned value by function. Initial value is zero.
// FUNC - 4-bit. Function. Defined functions:
//   Memory operations:
//   1 - memory read. Read memory cell from current memory address.
//   2 and 3 - memory read from memory and memory write to memory cell.
//       If opcode is 2 then write 0 to memory cell, otherwise write 1.
//   5 - memory address read. Read memory address cell from current memory address position.
//   6 and 7 - memory address read and memory address write from/to
//       current memory address position. If opcode is 6 then write 0, otherwise write 1.
//   9 - temp buffer read. Read temp buffer cell from current temp buffer position.
//   10 and 11 - temp buffer read and temp buffer write from/to
//       current temp buffer position. If opcode is 10 then write 0, otherwise write 1.
//   Memory operations returns value of read cell.
//   Movements:
//   0 - move forward position of memory address.
//       Returns read memory address cell from previous position.
//   4 - move backward position of memory address.
//       Returns 1 if movement done, otherwise returns 0.
//   8 - move forward position of temp buffer.
//       Returns read temp buffer cell from previous position.
//   12 - move backward position of temp buffer.
//        Returns 1 if movement done, otherwise returns 0.
//   Movement functions returns 1 if movement done, otherwise returns 0.
//   Special function:
//   15 - stop machine.
//   Addtional:
//   14 - create fork (higher order logic). It returns 0 for parent machine, 1 for child machine.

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

pub use gatesim;
use gatesim::Circuit;

use either::Either;

use serde::de::{DeserializeOwned, MapAccess, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use std::collections::{BTreeMap, HashMap};
use std::fmt::Debug;
use std::marker::PhantomData;
use std::str::FromStr;

const fn calc_log_bits(n: usize) -> usize {
    let nbits = usize::BITS - n.leading_zeros();
    if (1 << (nbits - 1)) == n {
        (nbits - 1) as usize
    } else {
        nbits as usize
    }
}

#[inline]
fn out_transform_u32(dest: &mut [u64], src: &[u32]) {
    let mut t0v0 = ((src[0]) & 0x55555555u32) | (((src[1]) & 0x55555555u32) << 1);
    let mut t0v1 = (((src[0]) & 0xaaaaaaaau32) >> 1) | ((src[1]) & 0xaaaaaaaau32);
    let mut t0v2 = ((src[2]) & 0x55555555u32) | (((src[3]) & 0x55555555u32) << 1);
    let mut t0v3 = (((src[2]) & 0xaaaaaaaau32) >> 1) | ((src[3]) & 0xaaaaaaaau32);
    let mut t0v4 = ((src[4]) & 0x55555555u32) | (((src[5]) & 0x55555555u32) << 1);
    let mut t0v5 = (((src[4]) & 0xaaaaaaaau32) >> 1) | ((src[5]) & 0xaaaaaaaau32);
    let mut t0v6 = ((src[6]) & 0x55555555u32) | (((src[7]) & 0x55555555u32) << 1);
    let mut t0v7 = (((src[6]) & 0xaaaaaaaau32) >> 1) | ((src[7]) & 0xaaaaaaaau32);
    let mut t0v8 = ((src[8]) & 0x55555555u32) | (((src[9]) & 0x55555555u32) << 1);
    let mut t0v9 = (((src[8]) & 0xaaaaaaaau32) >> 1) | ((src[9]) & 0xaaaaaaaau32);
    let mut t0v10 = ((src[10]) & 0x55555555u32) | (((src[11]) & 0x55555555u32) << 1);
    let mut t0v11 = (((src[10]) & 0xaaaaaaaau32) >> 1) | ((src[11]) & 0xaaaaaaaau32);
    let mut t0v12 = ((src[12]) & 0x55555555u32) | (((src[13]) & 0x55555555u32) << 1);
    let mut t0v13 = (((src[12]) & 0xaaaaaaaau32) >> 1) | ((src[13]) & 0xaaaaaaaau32);
    let mut t0v14 = ((src[14]) & 0x55555555u32) | (((src[15]) & 0x55555555u32) << 1);
    let mut t0v15 = (((src[14]) & 0xaaaaaaaau32) >> 1) | ((src[15]) & 0xaaaaaaaau32);
    let mut t0v16 = ((src[16]) & 0x55555555u32) | (((src[17]) & 0x55555555u32) << 1);
    let mut t0v17 = (((src[16]) & 0xaaaaaaaau32) >> 1) | ((src[17]) & 0xaaaaaaaau32);
    let mut t0v18 = ((src[18]) & 0x55555555u32) | (((src[19]) & 0x55555555u32) << 1);
    let mut t0v19 = (((src[18]) & 0xaaaaaaaau32) >> 1) | ((src[19]) & 0xaaaaaaaau32);
    let mut t0v20 = ((src[20]) & 0x55555555u32) | (((src[21]) & 0x55555555u32) << 1);
    let mut t0v21 = (((src[20]) & 0xaaaaaaaau32) >> 1) | ((src[21]) & 0xaaaaaaaau32);
    let mut t0v22 = ((src[22]) & 0x55555555u32) | (((src[23]) & 0x55555555u32) << 1);
    let mut t0v23 = (((src[22]) & 0xaaaaaaaau32) >> 1) | ((src[23]) & 0xaaaaaaaau32);
    let mut t0v24 = ((src[24]) & 0x55555555u32) | (((src[25]) & 0x55555555u32) << 1);
    let mut t0v25 = (((src[24]) & 0xaaaaaaaau32) >> 1) | ((src[25]) & 0xaaaaaaaau32);
    let mut t0v26 = ((src[26]) & 0x55555555u32) | (((src[27]) & 0x55555555u32) << 1);
    let mut t0v27 = (((src[26]) & 0xaaaaaaaau32) >> 1) | ((src[27]) & 0xaaaaaaaau32);
    let mut t0v28 = ((src[28]) & 0x55555555u32) | (((src[29]) & 0x55555555u32) << 1);
    let mut t0v29 = (((src[28]) & 0xaaaaaaaau32) >> 1) | ((src[29]) & 0xaaaaaaaau32);
    let mut t0v30 = ((src[30]) & 0x55555555u32) | (((src[31]) & 0x55555555u32) << 1);
    let mut t0v31 = (((src[30]) & 0xaaaaaaaau32) >> 1) | ((src[31]) & 0xaaaaaaaau32);
    let mut t0v32 = (t0v0 & 0x33333333u32) | ((t0v2 & 0x33333333u32) << 2);
    t0v0 = ((t0v0 & 0xccccccccu32) >> 2) | (t0v2 & 0xccccccccu32);
    t0v2 = (t0v1 & 0x33333333u32) | ((t0v3 & 0x33333333u32) << 2);
    t0v1 = ((t0v1 & 0xccccccccu32) >> 2) | (t0v3 & 0xccccccccu32);
    t0v3 = (t0v4 & 0x33333333u32) | ((t0v6 & 0x33333333u32) << 2);
    t0v4 = ((t0v4 & 0xccccccccu32) >> 2) | (t0v6 & 0xccccccccu32);
    t0v6 = (t0v5 & 0x33333333u32) | ((t0v7 & 0x33333333u32) << 2);
    t0v5 = ((t0v5 & 0xccccccccu32) >> 2) | (t0v7 & 0xccccccccu32);
    t0v7 = (t0v8 & 0x33333333u32) | ((t0v10 & 0x33333333u32) << 2);
    t0v8 = ((t0v8 & 0xccccccccu32) >> 2) | (t0v10 & 0xccccccccu32);
    t0v10 = (t0v9 & 0x33333333u32) | ((t0v11 & 0x33333333u32) << 2);
    t0v9 = ((t0v9 & 0xccccccccu32) >> 2) | (t0v11 & 0xccccccccu32);
    t0v11 = (t0v12 & 0x33333333u32) | ((t0v14 & 0x33333333u32) << 2);
    t0v12 = ((t0v12 & 0xccccccccu32) >> 2) | (t0v14 & 0xccccccccu32);
    t0v14 = (t0v13 & 0x33333333u32) | ((t0v15 & 0x33333333u32) << 2);
    t0v13 = ((t0v13 & 0xccccccccu32) >> 2) | (t0v15 & 0xccccccccu32);
    t0v15 = (t0v16 & 0x33333333u32) | ((t0v18 & 0x33333333u32) << 2);
    t0v16 = ((t0v16 & 0xccccccccu32) >> 2) | (t0v18 & 0xccccccccu32);
    t0v18 = (t0v17 & 0x33333333u32) | ((t0v19 & 0x33333333u32) << 2);
    t0v17 = ((t0v17 & 0xccccccccu32) >> 2) | (t0v19 & 0xccccccccu32);
    t0v19 = (t0v20 & 0x33333333u32) | ((t0v22 & 0x33333333u32) << 2);
    t0v20 = ((t0v20 & 0xccccccccu32) >> 2) | (t0v22 & 0xccccccccu32);
    t0v22 = (t0v21 & 0x33333333u32) | ((t0v23 & 0x33333333u32) << 2);
    t0v21 = ((t0v21 & 0xccccccccu32) >> 2) | (t0v23 & 0xccccccccu32);
    t0v23 = (t0v24 & 0x33333333u32) | ((t0v26 & 0x33333333u32) << 2);
    t0v24 = ((t0v24 & 0xccccccccu32) >> 2) | (t0v26 & 0xccccccccu32);
    t0v26 = (t0v25 & 0x33333333u32) | ((t0v27 & 0x33333333u32) << 2);
    t0v25 = ((t0v25 & 0xccccccccu32) >> 2) | (t0v27 & 0xccccccccu32);
    t0v27 = (t0v28 & 0x33333333u32) | ((t0v30 & 0x33333333u32) << 2);
    t0v28 = ((t0v28 & 0xccccccccu32) >> 2) | (t0v30 & 0xccccccccu32);
    t0v30 = (t0v29 & 0x33333333u32) | ((t0v31 & 0x33333333u32) << 2);
    t0v29 = ((t0v29 & 0xccccccccu32) >> 2) | (t0v31 & 0xccccccccu32);
    t0v31 = (t0v32 & 0x0f0f0f0fu32) | ((t0v3 & 0x0f0f0f0fu32) << 4);
    t0v3 = ((t0v32 & 0xf0f0f0f0u32) >> 4) | (t0v3 & 0xf0f0f0f0u32);
    t0v32 = (t0v2 & 0x0f0f0f0fu32) | ((t0v6 & 0x0f0f0f0fu32) << 4);
    t0v2 = ((t0v2 & 0xf0f0f0f0u32) >> 4) | (t0v6 & 0xf0f0f0f0u32);
    t0v6 = (t0v0 & 0x0f0f0f0fu32) | ((t0v4 & 0x0f0f0f0fu32) << 4);
    t0v0 = ((t0v0 & 0xf0f0f0f0u32) >> 4) | (t0v4 & 0xf0f0f0f0u32);
    t0v4 = (t0v1 & 0x0f0f0f0fu32) | ((t0v5 & 0x0f0f0f0fu32) << 4);
    t0v1 = ((t0v1 & 0xf0f0f0f0u32) >> 4) | (t0v5 & 0xf0f0f0f0u32);
    t0v5 = (t0v7 & 0x0f0f0f0fu32) | ((t0v11 & 0x0f0f0f0fu32) << 4);
    t0v7 = ((t0v7 & 0xf0f0f0f0u32) >> 4) | (t0v11 & 0xf0f0f0f0u32);
    t0v11 = (t0v10 & 0x0f0f0f0fu32) | ((t0v14 & 0x0f0f0f0fu32) << 4);
    t0v10 = ((t0v10 & 0xf0f0f0f0u32) >> 4) | (t0v14 & 0xf0f0f0f0u32);
    t0v14 = (t0v8 & 0x0f0f0f0fu32) | ((t0v12 & 0x0f0f0f0fu32) << 4);
    t0v8 = ((t0v8 & 0xf0f0f0f0u32) >> 4) | (t0v12 & 0xf0f0f0f0u32);
    t0v12 = (t0v9 & 0x0f0f0f0fu32) | ((t0v13 & 0x0f0f0f0fu32) << 4);
    t0v9 = ((t0v9 & 0xf0f0f0f0u32) >> 4) | (t0v13 & 0xf0f0f0f0u32);
    t0v13 = (t0v15 & 0x0f0f0f0fu32) | ((t0v19 & 0x0f0f0f0fu32) << 4);
    t0v15 = ((t0v15 & 0xf0f0f0f0u32) >> 4) | (t0v19 & 0xf0f0f0f0u32);
    t0v19 = (t0v18 & 0x0f0f0f0fu32) | ((t0v22 & 0x0f0f0f0fu32) << 4);
    t0v18 = ((t0v18 & 0xf0f0f0f0u32) >> 4) | (t0v22 & 0xf0f0f0f0u32);
    t0v22 = (t0v16 & 0x0f0f0f0fu32) | ((t0v20 & 0x0f0f0f0fu32) << 4);
    t0v16 = ((t0v16 & 0xf0f0f0f0u32) >> 4) | (t0v20 & 0xf0f0f0f0u32);
    t0v20 = (t0v17 & 0x0f0f0f0fu32) | ((t0v21 & 0x0f0f0f0fu32) << 4);
    t0v17 = ((t0v17 & 0xf0f0f0f0u32) >> 4) | (t0v21 & 0xf0f0f0f0u32);
    t0v21 = (t0v23 & 0x0f0f0f0fu32) | ((t0v27 & 0x0f0f0f0fu32) << 4);
    t0v23 = ((t0v23 & 0xf0f0f0f0u32) >> 4) | (t0v27 & 0xf0f0f0f0u32);
    t0v27 = (t0v26 & 0x0f0f0f0fu32) | ((t0v30 & 0x0f0f0f0fu32) << 4);
    t0v26 = ((t0v26 & 0xf0f0f0f0u32) >> 4) | (t0v30 & 0xf0f0f0f0u32);
    t0v30 = (t0v24 & 0x0f0f0f0fu32) | ((t0v28 & 0x0f0f0f0fu32) << 4);
    t0v24 = ((t0v24 & 0xf0f0f0f0u32) >> 4) | (t0v28 & 0xf0f0f0f0u32);
    t0v28 = (t0v25 & 0x0f0f0f0fu32) | ((t0v29 & 0x0f0f0f0fu32) << 4);
    t0v25 = ((t0v25 & 0xf0f0f0f0u32) >> 4) | (t0v29 & 0xf0f0f0f0u32);
    t0v29 = (t0v31 & 0x00ff00ffu32) | ((t0v5 & 0x00ff00ffu32) << 8);
    t0v5 = ((t0v31 & 0xff00ff00u32) >> 8) | (t0v5 & 0xff00ff00u32);
    t0v31 = (t0v32 & 0x00ff00ffu32) | ((t0v11 & 0x00ff00ffu32) << 8);
    t0v11 = ((t0v32 & 0xff00ff00u32) >> 8) | (t0v11 & 0xff00ff00u32);
    t0v32 = (t0v6 & 0x00ff00ffu32) | ((t0v14 & 0x00ff00ffu32) << 8);
    t0v6 = ((t0v6 & 0xff00ff00u32) >> 8) | (t0v14 & 0xff00ff00u32);
    t0v14 = (t0v4 & 0x00ff00ffu32) | ((t0v12 & 0x00ff00ffu32) << 8);
    t0v4 = ((t0v4 & 0xff00ff00u32) >> 8) | (t0v12 & 0xff00ff00u32);
    t0v12 = (t0v3 & 0x00ff00ffu32) | ((t0v7 & 0x00ff00ffu32) << 8);
    t0v3 = ((t0v3 & 0xff00ff00u32) >> 8) | (t0v7 & 0xff00ff00u32);
    t0v7 = (t0v2 & 0x00ff00ffu32) | ((t0v10 & 0x00ff00ffu32) << 8);
    t0v2 = ((t0v2 & 0xff00ff00u32) >> 8) | (t0v10 & 0xff00ff00u32);
    t0v10 = (t0v0 & 0x00ff00ffu32) | ((t0v8 & 0x00ff00ffu32) << 8);
    t0v0 = ((t0v0 & 0xff00ff00u32) >> 8) | (t0v8 & 0xff00ff00u32);
    t0v8 = (t0v1 & 0x00ff00ffu32) | ((t0v9 & 0x00ff00ffu32) << 8);
    t0v1 = ((t0v1 & 0xff00ff00u32) >> 8) | (t0v9 & 0xff00ff00u32);
    t0v9 = (t0v13 & 0x00ff00ffu32) | ((t0v21 & 0x00ff00ffu32) << 8);
    t0v13 = ((t0v13 & 0xff00ff00u32) >> 8) | (t0v21 & 0xff00ff00u32);
    t0v21 = (t0v19 & 0x00ff00ffu32) | ((t0v27 & 0x00ff00ffu32) << 8);
    t0v19 = ((t0v19 & 0xff00ff00u32) >> 8) | (t0v27 & 0xff00ff00u32);
    t0v27 = (t0v22 & 0x00ff00ffu32) | ((t0v30 & 0x00ff00ffu32) << 8);
    t0v22 = ((t0v22 & 0xff00ff00u32) >> 8) | (t0v30 & 0xff00ff00u32);
    t0v30 = (t0v20 & 0x00ff00ffu32) | ((t0v28 & 0x00ff00ffu32) << 8);
    t0v20 = ((t0v20 & 0xff00ff00u32) >> 8) | (t0v28 & 0xff00ff00u32);
    t0v28 = (t0v15 & 0x00ff00ffu32) | ((t0v23 & 0x00ff00ffu32) << 8);
    t0v15 = ((t0v15 & 0xff00ff00u32) >> 8) | (t0v23 & 0xff00ff00u32);
    t0v23 = (t0v18 & 0x00ff00ffu32) | ((t0v26 & 0x00ff00ffu32) << 8);
    t0v18 = ((t0v18 & 0xff00ff00u32) >> 8) | (t0v26 & 0xff00ff00u32);
    t0v26 = (t0v16 & 0x00ff00ffu32) | ((t0v24 & 0x00ff00ffu32) << 8);
    t0v16 = ((t0v16 & 0xff00ff00u32) >> 8) | (t0v24 & 0xff00ff00u32);
    t0v24 = (t0v17 & 0x00ff00ffu32) | ((t0v25 & 0x00ff00ffu32) << 8);
    t0v17 = ((t0v17 & 0xff00ff00u32) >> 8) | (t0v25 & 0xff00ff00u32);
    dest[0] = ((t0v29 & 0x0000ffffu32) | (t0v9 << 16)) as u64;
    dest[16] = ((t0v29 >> 16) | (t0v9 & 0xffff0000u32)) as u64;
    dest[1] = ((t0v31 & 0x0000ffffu32) | (t0v21 << 16)) as u64;
    dest[17] = ((t0v31 >> 16) | (t0v21 & 0xffff0000u32)) as u64;
    dest[2] = ((t0v32 & 0x0000ffffu32) | (t0v27 << 16)) as u64;
    dest[18] = ((t0v32 >> 16) | (t0v27 & 0xffff0000u32)) as u64;
    dest[3] = ((t0v14 & 0x0000ffffu32) | (t0v30 << 16)) as u64;
    dest[19] = ((t0v14 >> 16) | (t0v30 & 0xffff0000u32)) as u64;
    dest[4] = ((t0v12 & 0x0000ffffu32) | (t0v28 << 16)) as u64;
    dest[20] = ((t0v12 >> 16) | (t0v28 & 0xffff0000u32)) as u64;
    dest[5] = ((t0v7 & 0x0000ffffu32) | (t0v23 << 16)) as u64;
    dest[21] = ((t0v7 >> 16) | (t0v23 & 0xffff0000u32)) as u64;
    dest[6] = ((t0v10 & 0x0000ffffu32) | (t0v26 << 16)) as u64;
    dest[22] = ((t0v10 >> 16) | (t0v26 & 0xffff0000u32)) as u64;
    dest[7] = ((t0v8 & 0x0000ffffu32) | (t0v24 << 16)) as u64;
    dest[23] = ((t0v8 >> 16) | (t0v24 & 0xffff0000u32)) as u64;
    dest[8] = ((t0v5 & 0x0000ffffu32) | (t0v13 << 16)) as u64;
    dest[24] = ((t0v5 >> 16) | (t0v13 & 0xffff0000u32)) as u64;
    dest[9] = ((t0v11 & 0x0000ffffu32) | (t0v19 << 16)) as u64;
    dest[25] = ((t0v11 >> 16) | (t0v19 & 0xffff0000u32)) as u64;
    dest[10] = ((t0v6 & 0x0000ffffu32) | (t0v22 << 16)) as u64;
    dest[26] = ((t0v6 >> 16) | (t0v22 & 0xffff0000u32)) as u64;
    dest[11] = ((t0v4 & 0x0000ffffu32) | (t0v20 << 16)) as u64;
    dest[27] = ((t0v4 >> 16) | (t0v20 & 0xffff0000u32)) as u64;
    dest[12] = ((t0v3 & 0x0000ffffu32) | (t0v15 << 16)) as u64;
    dest[28] = ((t0v3 >> 16) | (t0v15 & 0xffff0000u32)) as u64;
    dest[13] = ((t0v2 & 0x0000ffffu32) | (t0v18 << 16)) as u64;
    dest[29] = ((t0v2 >> 16) | (t0v18 & 0xffff0000u32)) as u64;
    dest[14] = ((t0v0 & 0x0000ffffu32) | (t0v16 << 16)) as u64;
    dest[30] = ((t0v0 >> 16) | (t0v16 & 0xffff0000u32)) as u64;
    dest[15] = ((t0v1 & 0x0000ffffu32) | (t0v17 << 16)) as u64;
    dest[31] = ((t0v1 >> 16) | (t0v17 & 0xffff0000u32)) as u64;
}

pub fn circuit_table<T>(circuit: Circuit<T>) -> Vec<u64>
where
    T: Clone + Copy + PartialOrd + Ord,
    usize: TryFrom<T>,
    <usize as TryFrom<T>>::Error: Debug,
{
    let input_len = usize::try_from(circuit.input_len()).unwrap();
    let comb_num = 1 << input_len;
    let first_args = [
        0xaaaaaaaau32,
        0xccccccccu32,
        0xf0f0f0f0u32,
        0xff00ff00u32,
        0xffff0000u32,
    ];
    let input_len_rest = if input_len > 5 { input_len - 5 } else { 5 };
    let mut out = (0..(comb_num + 31) >> 5)
        .map(|i| {
            let mut out_tbl = [0u64; 32];
            let mut out_tbl_2 = [0u64; 32];
            let mut out = circuit.eval(
                first_args[0..std::cmp::min(input_len, 5)]
                    .into_iter()
                    .copied()
                    .chain((0..input_len_rest).map(|b| {
                        if ((i >> b) & 1) != 0 {
                            0xffffffffu32
                        } else {
                            0
                        }
                    })),
            );
            if (out.len() & 31) != 0 {
                out.resize((out.len() + 31) & !31usize, 0);
            }
            if out.len() <= 32 {
                out_transform_u32(&mut out_tbl, &out);
            } else {
                out_transform_u32(&mut out_tbl, &out[0..32]);
                out_transform_u32(&mut out_tbl_2, &out[32..64]);
                for i in 0..32 {
                    out_tbl[i] |= out_tbl_2[i] << 32;
                }
            }
            out_tbl
        })
        .flatten()
        .collect::<Vec<_>>();
    out.resize(1usize << input_len, 0);
    out
}

pub const MEM_CHUNK_WORD_LEN: u32 = 16;
pub const MEM_CHUNK_LEN: u32 = MEM_CHUNK_WORD_LEN * 32;
pub type MemChunk = [u32; MEM_CHUNK_WORD_LEN as usize];
pub const MEM_CHUNK_MASK: u32 = MEM_CHUNK_LEN - 1;

#[derive(thiserror::Error, Debug)]
pub enum MinInfMachineError {
    #[error("Invalid circuit input length")]
    InvalidCIrcuitInputLength,
    #[error("Invalid circuit output length")]
    InvalidCIrcuitOutputLength,
}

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
    trans_func: Either<Circuit<T>, Vec<u64>>,
    state: Vec<bool>,
    pub func_return: bool,
    pub mem_address_pos: u64,
    pub temp_buffer_pos: u64,
    pub mem_address: Vec<u32>,
    pub temp_buffer: Vec<u32>,
    #[serde(serialize_with = "memory_map_serialize")]
    #[serde(deserialize_with = "memory_map_deserialize")]
    memory: HashMap<Vec<u32>, HashMap<[u32; 2], MemChunk>>,
    pub stop: bool,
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
            let mut k = k
                .split(',')
                .map(|x| u32::from_str_radix(x, 16))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_| D::Error::custom("bad key"))?;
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

fn read_bitvec_bit(data: &Vec<u32>, pos: u64) -> bool {
    let cur_word: usize = (pos >> 5).try_into().unwrap();
    let cur_bit = pos & 31;
    if cur_word < data.len() {
        ((data[cur_word] >> cur_bit) & 1) != 0
    } else {
        false
    }
}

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

    pub fn new_with_table(table: Vec<u64>) -> Result<Self, MinInfMachineError> {
        let input_len = calc_log_bits(table.len());
        let state_len = input_len - 1;
        Ok(Self {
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

    pub fn read_mem_address_bit(&self) -> bool {
        read_bitvec_bit(&self.mem_address, self.mem_address_pos)
    }

    fn shrink_memory_address(&mut self) {
        shrink_bitvec(&mut self.mem_address);
    }

    pub fn read_write_mem_address_bit(&mut self, value: bool) -> bool {
        read_write_bitvec_bit(&mut self.mem_address, self.mem_address_pos, value)
    }

    pub fn read_temp_buffer_bit(&self) -> bool {
        read_bitvec_bit(&self.temp_buffer, self.temp_buffer_pos)
    }

    pub fn read_write_temp_buffer_bit(&mut self, value: bool) -> bool {
        read_write_bitvec_bit(&mut self.temp_buffer, self.temp_buffer_pos, value)
    }

    #[inline]
    fn get_mem_address_keys(&self) -> (&[u32], [u32; 2], u32) {
        get_mem_address_keys(&self.mem_address)
    }

    pub fn read_mem_bit(&mut self) -> bool {
        self.shrink_memory_address();
        let (chunk_addr, small_addr, bitpos) = self.get_mem_address_keys();
        if let Some(bigchunk) = self.memory.get(chunk_addr) {
            if let Some(chunk) = bigchunk.get(&small_addr) {
                ((chunk[(bitpos >> 5) as usize] >> (bitpos & 31)) & 1) != 0
            } else {
                false
            }
        } else {
            false
        }
    }

    pub fn read_write_mem_bit(&mut self, value: bool) -> bool {
        self.shrink_memory_address();
        let (chunk_addr, small_addr, bitpos) = self.get_mem_address_keys();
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

    pub fn init(&mut self) {
        self.init_state();
        self.memory.clear();
    }

    pub fn init_memory(&mut self) {
        self.memory.clear();
    }

    pub fn stopped(&self) -> bool {
        self.stop
    }

    pub fn state(&self) -> &[bool] {
        &self.state
    }
    pub fn set_state(&mut self, new_state: &[bool]) {
        assert_eq!(new_state.len(), self.state.len());
        self.state.copy_from_slice(new_state);
    }

    pub fn read_memory(&self, mut start: Vec<u32>, mut end: Vec<u32>) -> Vec<u32> {
        assert_eq!(start[0] & 31, 0);
        assert_eq!(end[0] & 31, 0);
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
                for v in start[1..].iter_mut() {
                    let (new_v, o) = v.overflowing_add(1);
                    *v = new_v;
                    if !o {
                        break;
                    }
                }
            }
        }
        out
    }

    pub fn write_memory(&mut self, mut start: Vec<u32>, input: &[u32]) {
        assert_eq!(start[0] & 31, 0);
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
                for v in start[1..].iter_mut() {
                    let (new_v, o) = v.overflowing_add(1);
                    *v = new_v;
                    if !o {
                        break;
                    }
                }
            }
        }
    }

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

    pub fn execute_cycles(&mut self, cycles: u64) -> u128 {
        for _ in 0..cycles {
            if self.stop {
                break;
            }
            self.execute_cycle();
        }
        self.cycle_no
    }

    pub fn execute(&mut self) -> u128 {
        while !self.stop {
            self.execute_cycle();
        }
        self.cycle_no
    }

    // if predicate returns true then break execution
    // returns (number of cycles, true if stopped by predicate)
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
    pub fn to_toml(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }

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
    }

    #[test]
    fn test_min_infmachine_execute_cycle() {
        let mut machine = MinInfMachine {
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
    }

    #[test]
    fn test_circuit_table() {
        let circuit = Circuit::<u32>::new(4, [], (0..4).map(|i| (i, true))).unwrap();
        let tbl = circuit_table(circuit);
        assert_eq!(tbl, (0..16).rev().collect::<Vec<_>>());
        println!("{:?}", tbl);
        let circuit = Circuit::<u32>::new(8, [], (0..8).map(|i| (i, true))).unwrap();
        let tbl = circuit_table(circuit);
        assert_eq!(tbl, (0..1 << 8).rev().collect::<Vec<_>>());
        let circuit = Circuit::<u32>::new(16, [], (0..16).map(|i| (i, true))).unwrap();
        let tbl = circuit_table(circuit);
        assert_eq!(tbl, (0..1 << 16).rev().collect::<Vec<_>>());
        let xor_mask = 0x2fa101b_cda35651u64;
        let circuit = Circuit::<u32>::new(
            16,
            [],
            (0..64).map(|i| (i & 15, ((xor_mask >> i) & 1) != 0)),
        )
        .unwrap();
        let tbl = circuit_table(circuit);
        assert_eq!(
            tbl,
            (0..1 << 16)
                .map(|i| ((i + (i << 16) + (i << 32) + (i << 48)) ^ xor_mask))
                .collect::<Vec<_>>()
        );
        let circuit = Circuit::<u32>::new(
            16,
            [],
            (0..48).map(|i| (i & 15, ((xor_mask >> i) & 1) != 0)),
        )
        .unwrap();
        let tbl = circuit_table(circuit);
        assert_eq!(
            tbl,
            (0..1 << 16)
                .map(|i| ((i + (i << 16) + (i << 32)) ^ xor_mask) & ((1u64 << 48) - 1))
                .collect::<Vec<_>>()
        );
    }
}
