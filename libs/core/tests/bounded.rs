use cipher_core::{BoundedBuffer, BoundedQueue, ErrorCode};

#[test]
fn queue_reports_full_and_preserves_fifo_order() {
    let mut queue = BoundedQueue::<i32, 2>::new();
    queue.push(10).unwrap();
    queue.push(20).unwrap();
    assert_eq!(
        queue.push(30).unwrap_err().code(),
        ErrorCode::CapacityExceeded
    );
    assert_eq!(queue.len(), 2);
    assert!(queue.full());
    assert_eq!(queue.try_pop(), Some(10));
    assert_eq!(queue.try_pop(), Some(20));
    assert_eq!(queue.try_pop(), None);
}

#[test]
fn buffer_rejects_oversize_input_without_partial_mutation() {
    let mut buffer = BoundedBuffer::<4>::new();
    buffer.assign(&[1, 2, 3]).unwrap();
    assert_eq!(
        buffer.assign(&[0; 5]).unwrap_err().code(),
        ErrorCode::CapacityExceeded
    );
    assert_eq!(buffer.bytes(), &[1, 2, 3]);
}
