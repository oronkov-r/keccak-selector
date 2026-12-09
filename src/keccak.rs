const ROUNDS: usize = 24;
const RATE: usize = 136;

const RNDC: [u64; ROUNDS] = [
    0x0000000000000001,
    0x0000000000008082,
    0x800000000000808a,
    0x8000000080008000,
    0x000000000000808b,
    0x0000000080000001,
    0x8000000080008081,
    0x8000000000008009,
    0x000000000000008a,
    0x0000000000000088,
    0x0000000080008009,
    0x000000008000000a,
    0x000000008000808b,
    0x800000000000008b,
    0x8000000000008089,
    0x8000000000008003,
    0x8000000000008002,
    0x8000000000000080,
    0x000000000000800a,
    0x800000008000000a,
    0x8000000080008081,
    0x8000000000008080,
    0x0000000080000001,
    0x8000000080008008,
];

const ROTC: [u32; ROUNDS] = [
    1, 3, 6, 10, 15, 21, 28, 36, 45, 55, 2, 14, 27, 41, 56, 8, 25, 43, 62, 18, 39, 61, 20, 44,
];

const PILN: [usize; ROUNDS] = [
    10, 7, 11, 17, 18, 3, 5, 16, 8, 21, 24, 4, 15, 23, 19, 13, 12, 2, 20, 14, 22, 9, 6, 1,
];

pub fn keccak256(input: &[u8]) -> [u8; 32] {
    let mut state = [0u64; 25];
    let mut offset = 0;
    while offset + RATE <= input.len() {
        absorb(&mut state, &input[offset..offset + RATE]);
        offset += RATE;
    }

    let mut block = [0u8; RATE];
    let tail = &input[offset..];
    block[..tail.len()].copy_from_slice(tail);
    block[tail.len()] ^= 0x01;
    block[RATE - 1] ^= 0x80;
    absorb(&mut state, &block);

    let mut digest = [0u8; 32];
    for (i, byte) in digest.iter_mut().enumerate() {
        *byte = ((state[i / 8] >> (8 * (i % 8))) & 0xff) as u8;
    }
    digest
}

fn absorb(state: &mut [u64; 25], block: &[u8]) {
    for lane in 0..RATE / 8 {
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(&block[lane * 8..lane * 8 + 8]);
        state[lane] ^= u64::from_le_bytes(bytes);
    }
    keccak_f(state);
}

fn keccak_f(state: &mut [u64; 25]) {
    for round in 0..ROUNDS {
        let mut c = [0u64; 5];
        for x in 0..5 {
            c[x] = state[x] ^ state[x + 5] ^ state[x + 10] ^ state[x + 15] ^ state[x + 20];
        }
        for x in 0..5 {
            let d = c[(x + 4) % 5] ^ c[(x + 1) % 5].rotate_left(1);
            for y in 0..5 {
                state[x + 5 * y] ^= d;
            }
        }

        let mut last = state[1];
        for i in 0..ROUNDS {
            let j = PILN[i];
            let tmp = state[j];
            state[j] = last.rotate_left(ROTC[i]);
            last = tmp;
        }

        for y in 0..5 {
            let mut row = [0u64; 5];
            for x in 0..5 {
                row[x] = state[x + 5 * y];
            }
            for x in 0..5 {
                state[x + 5 * y] = row[x] ^ ((!row[(x + 1) % 5]) & row[(x + 2) % 5]);
            }
        }

        state[0] ^= RNDC[round];
    }
}
