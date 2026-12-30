// Include in a test build with the OS SendInput import removed.
use std::sync::Mutex;
static LOG: Mutex<Vec<[u32; 10]>> = Mutex::new(Vec::new());
unsafe fn SendInput(n: u32, p: *const [u32; 10], sz: i32) -> u32 {
    assert_eq!(sz, 40);
    LOG.lock()
        .unwrap()
        .extend_from_slice(std::slice::from_raw_parts(p, n as usize));
    n
}
#[test]
fn gestures() {
    unsafe {
        assert!(send(126));
        let events = std::mem::take(&mut *LOG.lock().unwrap());
        assert_eq!(events.len(), 2);
        assert_eq!(events[0][0], 1);
        assert_eq!(events[0][2] & 65535, 126);
        assert_eq!(events[0][3], 0);
        assert_eq!(events[1][3], 2);
        for (level, count) in [2, 6, 16].into_iter().enumerate() {
            assert!(motion(level));
            let events = std::mem::take(&mut *LOG.lock().unwrap());
            assert_eq!(events.len(), count);
            assert!(events.iter().all(|e| e[0] == 0 && e[5] == 1));
            for axis in [2, 3] {
                assert_eq!(events.iter().map(|e| e[axis] as i32).sum::<i32>(), 0);
            }
        }
    }
    for lang in LABELS {
        assert_eq!(lang.split('|').count(), 22);
    }
}
