//! Invalid instruction encodings and signed arithmetic boundaries.

use super::*;

pub(crate) const ZERO_OPERAND_PROGRAM: &[u16] = &[0x413d, 0x0100, 0x0200, 0x0800, 0x4801];

pub(crate) const INVALID_STACK_PROGRAMS: &[(&[u16], usize, &str)] = &[
    (&[0x0800, 0x4801], 0, "EMC operand underflow"),
    (
        &[0x4d01, 0x4602, 0x4801],
        1,
        "EMC local outside active frame",
    ),
    (&[0x443d, 0x4801], 1, "invalid EMC return frame"),
    (
        // provenance: Authored nested call and return sequence targets invalid stack frames.
        &[
            0x4201, 0x8003, 0x4801, 0x4201, 0x8006, 0x4801, 0x4701, 0x4801,
        ],
        4,
        "EMC operand is not a scalar",
    ),
    (
        // provenance: Authored sequence selects a corrupt saved stack index.
        &[
            0x4201, 0x8003, 0x4801, 0x4201, 0x8006, 0x4801, 0x445a, 0x4b01, 0x4801,
        ],
        7,
        "invalid EMC return markers",
    ),
];

#[test]
fn instructions_without_an_encoded_argument_use_zero() {
    let p = program(ZERO_OPERAND_PROGRAM).unwrap();
    let mut vm = Vm::new(&p, 0).unwrap();
    assert_eq!(vm.step(&p), Ok(Step::Advanced));
    assert_eq!(vm.result, 61);
    assert_eq!(vm.step(&p), Ok(Step::Advanced));
    assert_eq!(vm.result, 0);
    assert_eq!(vm.step(&p), Ok(Step::Advanced));
    assert_eq!(vm.stack(), [StackValue::Word(0)]);
    assert_eq!(vm.step(&p), Ok(Step::Advanced));
    assert_eq!(vm.step(&p), Ok(Step::Halted));
}

#[test]
fn invalid_stack_access_and_corrupt_nested_return_leave_the_machine_unchanged() {
    for &(words, steps, expected) in INVALID_STACK_PROGRAMS {
        let p = program(words).unwrap();
        let mut vm = Vm::new(&p, 0).unwrap();
        for _ in 0..steps {
            assert_eq!(vm.step(&p), Ok(Step::Advanced), "{expected}");
        }
        if expected == "invalid EMC return markers" {
            assert_eq!(vm.frame_base(), 2);
            assert_eq!(
                vm.stack(),
                [StackValue::ReturnAddress(2), StackValue::Word(90)]
            );
        }
        let before = vm.clone();
        assert_eq!(vm.step(&p), Err(Error(expected)));
        assert_eq!(vm, before);
    }
}

#[test]
fn decode_rejects_malformed_dimensions_operands_and_order_entries() {
    assert_eq!(Module::from_name("PRACTICE.EMC"), None);
    for (words, expected) in [
        (&[][..], "invalid EMC program dimensions"),
        (&[0x4505, 0x4801], "invalid EMC register"),
        (&[0x4600, 0x4801], "invalid EMC frame slot"),
        (&[0x4c7f, 0x4801], "invalid EMC stack adjustment"),
        (&[0x2300], "truncated EMC operand"),
        (&[0x4201], "missing EMC call jump"),
        (
            &[0x4201, 0x4102, 0x4801],
            "invalid EMC compiler call sequence",
        ),
        (&[0x440b], "EMC fallthrough outside program"),
    ] {
        assert_eq!(program(words).unwrap_err().to_string(), expected);
    }

    let mut script = EmcScript {
        order: vec![1],
        bytecode: [0x2300u16, 0x1257, 0x4801]
            .into_iter()
            .flat_map(u16::to_be_bytes)
            .collect(),
    };
    assert_eq!(
        Program::decode(Module::Unit, &script).unwrap_err(),
        Error("invalid EMC order target")
    );
    script.order = vec![0, 2];
    let decoded = Program::decode(Module::Unit, &script).unwrap();
    assert_eq!(decoded.order(), &[0, 2]);
    assert_eq!(
        decoded.instructions()[&0].operation,
        Operation::Push(0x1257)
    );
    assert_eq!(
        Vm::inactive(Module::Build).restart(&decoded, 0),
        Err(Error("EMC module mismatch"))
    );
    assert_eq!(
        Vm::inactive(Module::Team).step(&decoded),
        Err(Error("EMC module mismatch"))
    );
    assert_eq!(Vm::inactive(Module::Unit).step(&decoded), Ok(Step::Halted));
}

#[test]
fn signed_arithmetic_wraps_and_division_errors_leave_the_stack_intact() {
    for (op, left, right, expected) in [
        (10, -119, 59, Ok(-7021)),
        (11, -1007, 17, Ok(-59)),
        (11, i16::MIN, -1, Ok(i16::MIN)),
        (16, -1009, 17, Ok(-6)),
        (16, i16::MIN, -1, Ok(0)),
        (13, -223, 21, Ok(0)),
        (14, 0x3172, 0x3e55, Ok(0x3050)),
        (15, 0x3172, 0x3e55, Ok(0x3f77)),
        (17, 0x3172, 0x3e55, Ok(0x0f27)),
        (11, 37, 0, Err(Error("EMC division by zero"))),
        (16, -37, 0, Err(Error("EMC remainder by zero"))),
    ] {
        let code = program(&[
            0x2300,
            left as u16,
            0x2300,
            right as u16,
            0x5100 | op,
            0x4800,
            0x4801,
        ])
        .unwrap();
        let mut vm = Vm::new(&code, 0).unwrap();
        vm.step(&code).unwrap();
        vm.step(&code).unwrap();
        let before = vm.clone();
        if let Ok(value) = expected {
            vm.step(&code).unwrap();
            vm.step(&code).unwrap();
            assert_eq!(vm.result, value);
            assert!(vm.stack().is_empty());
        } else {
            assert_eq!(vm.step(&code), expected.map(|_| Step::Advanced));
            assert_eq!(vm, before);
        }
    }

    let code = program(&[0x44f2, 0x5001, 0x5002, 0x4800, 0x4801]).unwrap();
    let mut vm = Vm::new(&code, 0).unwrap();
    for _ in 0..4 {
        assert_eq!(vm.step(&code), Ok(Step::Advanced));
    }
    assert_eq!(vm.result, -15);
}
