pub fn day8() {
    let seed = b"mrsnwqfb";
    let pass_start = 1631;
    let pass_len = 16;
    let mut s: Vec<u8> = seed.into();
    let mut i = 0;
    while s.len() < pass_start + pass_len {
        let mut slice: Vec<u8> = s[i..i+i+1].into();
        slice.reverse();
        s.extend(slice);
        i += 1;
    }
    let slice: &[u8] = &s[pass_start - 1..pass_start+pass_len - 1];
    println!("Day 8 part 1: {}", slice.escape_ascii());
}
