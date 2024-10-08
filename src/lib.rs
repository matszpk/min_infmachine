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
//   4 - move backward position of memory address.
//   8 - move forward position of temp buffer.
//   12 - move backward position of temp buffer.
//   Movement functions returns 1 if movement done, otherwise returns 0.
//   Special function:
//   15 - stop machine.
//   Addtional:
//   14 - create fork (higher order logic). It returns 0 for parent machine, 1 for child machine.

use gatesim::Circuit;

use std::collections::HashMap;
use std::fmt::Debug;

#[derive(thiserror::Error, Debug)]
pub enum MinInfMachineError {
    #[error("Invalid circuit input length")]
    InvalidCIrcuitInputLength,
    #[error("Invalid circuit output length")]
    InvalidCIrcuitOutputLength,
}

pub struct MinInfMachine<T: Clone + Copy> {
    circuit: Circuit<T>,
    state: Vec<bool>,
    mem_address_pos: u64,
    temp_buffer_pos: u64,
    mem_address: u128,
    temp_buffer: Vec<u32>,
    memory: HashMap<u128, [u32; 8]>,
}

impl<T> MinInfMachine<T>
where
    T: Clone + Copy,
    usize: TryFrom<T>,
    <usize as TryFrom<T>>::Error: Debug,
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
            circuit,
            state: vec![false; state_len],
            mem_address_pos: 0,
            temp_buffer_pos: 0,
            mem_address: 0,
            temp_buffer: vec![],
            memory: HashMap::new(),
        })
    }
}
