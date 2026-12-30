use std::fmt;
use std::mem::MaybeUninit;

use libc::c_void;
use nix::unistd::Pid;

use crate::errors::*;
use crate::register::Word;

const VOID: Word = Word::MAX;

/// The definition of `user_regs_struct` is missing in the rust libc
/// binding crate for some target, e.g. x86 musl and x86 android and
/// x86_64 android. Since they are the same, we define them here manually.
///
/// On x86 and x86_64, `user_regs_struct` in `<sys/user.h>` is used.
/// For x86: https://github.com/bminor/glibc/blob/3908fa933a4354309225af616d9242f595e11ccf/sysdeps/unix/sysv/linux/x86/sys/user.h#L131
/// For x86_64: https://github.com/bminor/glibc/blob/3908fa933a4354309225af616d9242f595e11ccf/sysdeps/unix/sysv/linux/x86/sys/user.h#L42
#[cfg(all(target_arch = "x86", any(target_os = "android", target_os = "linux")))]
#[repr(C)]
#[derive(Debug, Eq, Hash, PartialEq, Clone, Copy)]
pub struct user_regs_struct {
    pub ebx: libc::c_long,
    pub ecx: libc::c_long,
    pub edx: libc::c_long,
    pub esi: libc::c_long,
    pub edi: libc::c_long,
    pub ebp: libc::c_long,
    pub eax: libc::c_long,
    pub xds: libc::c_long,
    pub xes: libc::c_long,
    pub xfs: libc::c_long,
    pub xgs: libc::c_long,
    pub orig_eax: libc::c_long,
    pub eip: libc::c_long,
    pub xcs: libc::c_long,
    pub eflags: libc::c_long,
    pub esp: libc::c_long,
    pub xss: libc::c_long,
}

#[cfg(all(
    target_arch = "x86_64",
    any(target_os = "android", target_os = "linux")
))]
#[repr(C)]
#[derive(Debug, Eq, Hash, PartialEq, Clone, Copy)]
pub struct user_regs_struct {
    pub r15: libc::c_ulonglong,
    pub r14: libc::c_ulonglong,
    pub r13: libc::c_ulonglong,
    pub r12: libc::c_ulonglong,
    pub rbp: libc::c_ulonglong,
    pub rbx: libc::c_ulonglong,
    pub r11: libc::c_ulonglong,
    pub r10: libc::c_ulonglong,
    pub r9: libc::c_ulonglong,
    pub r8: libc::c_ulonglong,
    pub rax: libc::c_ulonglong,
    pub rcx: libc::c_ulonglong,
    pub rdx: libc::c_ulonglong,
    pub rsi: libc::c_ulonglong,
    pub rdi: libc::c_ulonglong,
    pub orig_rax: libc::c_ulonglong,
    pub rip: libc::c_ulonglong,
    pub cs: libc::c_ulonglong,
    pub eflags: libc::c_ulonglong,
    pub rsp: libc::c_ulonglong,
    pub ss: libc::c_ulonglong,
    pub fs_base: libc::c_ulonglong,
    pub gs_base: libc::c_ulonglong,
    pub ds: libc::c_ulonglong,
    pub es: libc::c_ulonglong,
    pub fs: libc::c_ulonglong,
    pub gs: libc::c_ulonglong,
}

#[cfg(all(
    any(target_arch = "x86", target_arch = "x86_64"),
    any(target_os = "android", target_os = "linux")
))]
#[repr(C)]
#[derive(Debug, Eq, Hash, PartialEq, Clone, Copy)]
pub struct RegisterSet(pub user_regs_struct);

/// On arm, use `user_regs` instead of `user_regs_struct`.
/// See: https://github.com/bminor/glibc/blob/3908fa933a4354309225af616d9242f595e11ccf/sysdeps/unix/sysv/linux/arm/sys/user.h#L43
///
/// Note: Entries 0-15 match r0..r15
///       Entry 16 is used to store the CPSR register.
///       Entry 17 is used to store the "orig_r0" value.
#[cfg(any(target_arch = "arm"))]
#[repr(C)]
#[derive(Debug, Eq, Hash, PartialEq, Clone, Copy)]
pub struct RegisterSet(pub [libc::c_ulong; 18]);

/// See: https://github.com/bminor/glibc/blob/3908fa933a4354309225af616d9242f595e11ccf/sysdeps/unix/sysv/linux/aarch64/sys/user.h#L22
#[cfg(any(target_arch = "aarch64"))]
#[repr(C)]
#[derive(Debug, Eq, Hash, PartialEq, Clone, Copy)]
pub struct RegisterSet {
    pub regs: [libc::c_ulonglong; 31],
    pub sp: libc::c_ulonglong,
    pub pc: libc::c_ulonglong,
    pub pstate: libc::c_ulonglong,
}

#[cfg(any(target_arch = "aarch64"))]
const NT_PRSTATUS: usize = 1;
/// ARM system call number
#[cfg(any(target_arch = "aarch64"))]
const NT_ARM_SYSTEM_CALL: usize = 0x404;

#[cfg(any(
    all(
        target_os = "android",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ),
    all(target_os = "linux", target_arch = "aarch64"),
))]
const PTRACE_GETREGS: usize = 12;

#[cfg(not(any(
    all(
        target_os = "android",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ),
    all(target_os = "linux", target_arch = "aarch64"),
)))]
const PTRACE_GETREGS: usize = libc::PTRACE_GETREGS as _;

#[cfg(any(
    all(
        target_os = "android",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ),
    all(target_os = "linux", target_arch = "aarch64"),
))]
const PTRACE_SETREGS: usize = 13;

#[cfg(not(any(
    all(
        target_os = "android",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ),
    all(target_os = "linux", target_arch = "aarch64"),
)))]
const PTRACE_SETREGS: usize = libc::PTRACE_SETREGS as _;

#[cfg(any(target_arch = "aarch64"))]
const PTRACE_GETREGSET: usize = 0x4204;

#[cfg(any(target_arch = "aarch64"))]
const PTRACE_SETREGSET: usize = 0x4205;

impl RegisterSet {
    fn get_from_tracee(pid: Pid) -> Result<Self> {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "arm"))]
        {
            let mut data = MaybeUninit::uninit();
            let res = unsafe {
                libc::ptrace(
                    PTRACE_GETREGS as _,
                    libc::pid_t::from(pid),
                    std::ptr::null_mut::<c_void>(),
                    data.as_mut_ptr() as *const _ as *const c_void,
                )
            };
            nix::errno::Errno::result(res)?;
            Ok(Self(unsafe { data.assume_init() }))
        }
        #[cfg(any(target_arch = "aarch64"))]
        {
            let mut data = MaybeUninit::uninit();
            let expected_len = std::mem::size_of::<RegisterSet>();
            let mut regs = libc::iovec {
                iov_base: data.as_mut_ptr() as *mut c_void,
                iov_len: expected_len,
            };
            let res = unsafe {
                libc::ptrace(
                    PTRACE_GETREGSET as _,
                    libc::pid_t::from(pid),
                    NT_PRSTATUS,
                    &mut regs as *mut _ as *mut c_void,
                )
            };
            nix::errno::Errno::result(res)?;
            if regs.iov_len != expected_len {
                return Err(Error::errno_with_msg(
                    Errno::EIO,
                    format!(
                        "PTRACE_GETREGSET returned {} bytes, expected {}",
                        regs.iov_len, expected_len
                    ),
                ));
            }
            Ok(unsafe { data.assume_init() })
        }
    }

    fn set_to_tracee(&self, pid: Pid) -> Result<()> {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "arm"))]
        {
            let res = unsafe {
                libc::ptrace(
                    PTRACE_SETREGS as _,
                    libc::pid_t::from(pid),
                    std::ptr::null_mut::<c_void>(),
                    &self.0 as *const _ as *const c_void,
                )
            };
            nix::errno::Errno::result(res).map(drop)?;
            Ok(())
        }
        #[cfg(any(target_arch = "aarch64"))]
        {
            let regs = libc::iovec {
                iov_base: self as *const _ as *mut c_void,
                iov_len: std::mem::size_of::<RegisterSet>(),
            };
            let res = unsafe {
                libc::ptrace(
                    PTRACE_SETREGSET as _,
                    libc::pid_t::from(pid),
                    NT_PRSTATUS,
                    &regs as *const _ as *const c_void,
                )
            };
            nix::errno::Errno::result(res)?;
            Ok(())
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum RegVersion {
    Current = 0,  // indicates current registers value
    Original = 1, // the original registers value of the syscall
    Modified = 2, // registers value modified during syscall enter translation
}
use self::RegVersion::*;

#[derive(Debug, Copy, Clone)]
#[allow(dead_code)]
pub enum SysArgIndex {
    SysArg1 = 0,
    SysArg2,
    SysArg3,
    SysArg4,
    SysArg5,
    SysArg6,
}
use self::SysArgIndex::*;

#[derive(Debug, Copy, Clone)]
pub enum Register {
    SysNum,
    SysArg(SysArgIndex),
    SysResult,
    StackPointer,
}
use self::Register::*;

/// This struct is used to store registers information of tracee. It is designed
/// to be able to store three versions of values, one active and two snapshot
/// versions, each version is able to store a set of register values.
/// - [`Current`]: This version is the only active version that is allowed to
///   set specific register values directly.
/// - [`Original`]: This version stores the original register value, whose value
///   is usually taken from ptrace(PTRACE_GETREGS)
/// - [`Modified`]: A snapshot of the modified register value. The register
///   values are usually modified during the syscall-enter-stop phase, and a
///   snapshot is generated for them
///
/// Some main operations on these registers are also provided:
/// - `fetch_regs()`: Use ptrace(PTRACE_GETREGS) to fetch the current register
///   value of the tracee process, and save it to the [`Current`] version.
/// - `save_current_regs()`: Copy the register value of the [`Current`] version
///   to the other slot of the specified version
/// - `push_regs()`: Decide whether to overwrite the [`Current`] version of the
///   value with the [`Original`] version based on the `regs_were_changed` and
///   `restore_original_regs` fields (**Note that syscall return value will not be
///   overwrite**). Then the [`Current`] version of the register value will be
///   pushed to the tracee process.
/// - `get()`: Get the value of a specific register in the specified version.
/// - `set()`: Set the value of a specific register for the [`Current`] version.
///
/// [`Current`]: RegVersion::Current
/// [`Original`]: RegVersion::Original
/// [`Modified`]: RegVersion::Modified
#[derive(Debug)]
pub struct Registers {
    /// Pid of the tracee that it was generated from
    pid: Pid,
    registers: [Option<RegisterSet>; 3],
    regs_were_changed: bool,
    restore_original_regs: bool,
}

#[allow(dead_code)]
impl Registers {
    /// Creates an empty registers bundle.
    pub fn new(pid: Pid) -> Self {
        Self {
            pid: pid,
            registers: [None, None, None],
            regs_were_changed: false,
            restore_original_regs: false,
        }
    }

    #[cfg(test)]
    /// Same, but with the initial regs. Useful for tests.
    pub fn from(pid: Pid, raw_regs: RegisterSet) -> Self {
        Self {
            pid: pid,
            registers: [Some(raw_regs), None, None],
            regs_were_changed: false,
            restore_original_regs: false,
        }
    }

    /// Retrieves a value from one of the registers.
    ///
    /// It does not require the registers to be mutable,
    /// so we allow any register version (even original).
    ///
    /// # Safety
    ///
    /// Be sure that the register version you're asking for exists,
    /// otherwise the program will simply panic.
    /// It is like this so that a backtrace can be retrieved,
    /// in order to remedy the issue so that it doesn't happen again.
    #[inline]
    pub fn get(&self, version: RegVersion, register: Register) -> Word {
        let raw_regs = self.get_regs(version);

        self.get_raw(raw_regs, register)
    }

    /// Modifies the value of one of the `Current` registers.
    ///
    /// If `new_value` is the same as the current one, `regs_were_changed`
    /// is not toggled, in order to avoid unnecessary `push_regs`.
    ///
    /// # Safety
    ///
    /// Be sure that the `Current` registers exist, otherwise the program will
    /// panic. It is like this so that a backtrace can be retrieved,
    /// in order to remedy the issue so that it doesn't happen again.
    #[inline]
    pub fn set(&mut self, register: Register, new_value: Word, justification: &'static str) {
        let current_value = self.get(Current, register);

        //TODO: log DEBUG
        debug!(
            "-- {}, Modifying current reg: {:?}, current_value: {:#x}, new_value: {:#x}, {}",
            self.pid, register, current_value, new_value, justification
        );

        if current_value == new_value {
            return;
        }
        self.set_raw(register, new_value);
        self.regs_were_changed = true;
    }

    /// Saves the `Current` registers into the given `version` ones.
    ///
    /// This is the only way to modify the `Original` and `Modified` registers
    /// in this structure.
    ///
    /// Requires the `Current` registers to be defined.
    #[inline]
    pub fn save_current_regs(&mut self, version: RegVersion) {
        if version != Current {
            let current_regs = *self.get_regs(Current);

            self.registers[version as usize] = Some(current_regs);
        }
        if version == Original {
            self.regs_were_changed = false;
        }
    }

    /// Retrieves all tracee's general purpose registers, and stores them
    /// in the `Current` registers.
    pub fn fetch_regs(&mut self) -> Result<()> {
        // Notice the ? at the end, which is the equivalent of `try!`.
        // It will return the error if there is one.
        let regs = RegisterSet::get_from_tracee(self.pid)?;

        self.registers[Current as usize] = Some(regs);
        Ok(())
    }

    /// Pushes the `Current` cached general purpose registers back to
    /// the process, if necessary.
    ///
    /// Requires `Current` registers to be defined, and `Original` if
    /// `restore_original_regs` is enabled.
    pub fn push_regs(&mut self) -> Result<()> {
        if !self.regs_were_changed {
            return Ok(());
        }

        if self.restore_original_regs {
            self.restore_regs();
        }

        #[cfg(any(target_arch = "arm"))]
        {
            // On ARM, a special ptrace request is required to change
            // effectively the syscall number during a ptrace-stop.
            // See man page ptrace(2).
            let current_sysnum = self.get_sys_num(Current);
            if current_sysnum != self.get_sys_num(Original) {
                // The value of `PTRACE_SET_SYSCALL` is defined here: https://github.com/bminor/glibc/blob/3908fa933a4354309225af616d9242f595e11ccf/sysdeps/unix/sysv/linux/arm/sys/ptrace.h#L110
                const PTRACE_SET_SYSCALL: usize = 23;
                let res =
                    unsafe { libc::ptrace(PTRACE_SET_SYSCALL as _, self.pid, 0, current_sysnum) };
                nix::errno::Errno::result(res).map(drop).with_context(|| {
                    format!("Failed to set syscall number for tracee({})", self.pid)
                })?;
            }
        }

        #[cfg(any(target_arch = "aarch64"))]
        {
            // On arch64, we need a special ptrace(PTRACE_SETREGSET) call
            // to change effectively the syscall number during a ptrace-stop.
            // See man page ptrace(2).
            let current_sysnum = self.get_sys_num(Current);
            if current_sysnum != self.get_sys_num(Original) {
                let regs = libc::iovec {
                    iov_base: &current_sysnum as *const _ as *mut c_void,
                    iov_len: std::mem::size_of_val(&current_sysnum),
                };
                let res = unsafe {
                    libc::ptrace(
                        PTRACE_SETREGSET as _,
                        libc::pid_t::from(self.pid),
                        NT_ARM_SYSTEM_CALL,
                        &regs as *const _ as *const c_void,
                    )
                };
                nix::errno::Errno::result(res).map(drop).with_context(|| {
                    format!("Failed to set syscall number for tracee({})", self.pid)
                })?;
            }
        }

        let pid = self.pid;
        let current_regs = self.get_mut_regs(Current);

        current_regs.set_to_tracee(pid)?;
        Ok(())
    }

    /// Utility function to retrieve the corresponding register's value
    /// from a `user_regs_struct` structure.
    ///
    /// This function relies on the ABI mapping implemented through the
    /// `get_reg!` macro.
    #[inline]
    fn get_raw(&self, raw_regs: &RegisterSet, register: Register) -> Word {
        return match register {
            SysNum => get_reg!(raw_regs, SysNum),
            SysArg(SysArg1) => get_reg!(raw_regs, SysArg1),
            SysArg(SysArg2) => get_reg!(raw_regs, SysArg2),
            SysArg(SysArg3) => get_reg!(raw_regs, SysArg3),
            SysArg(SysArg4) => get_reg!(raw_regs, SysArg4),
            SysArg(SysArg5) => get_reg!(raw_regs, SysArg5),
            SysArg(SysArg6) => get_reg!(raw_regs, SysArg6),
            SysResult => get_reg!(raw_regs, SysResult),
            StackPointer => get_reg!(raw_regs, StackPointer),
        } as _;
    }

    /// Utility function to modify the corresponding register's value
    /// of a `user_regs_struct` structure.
    ///
    /// Though only the `Current` regs are allowed to be modified directly
    /// (the others are created through saves), so this function only
    /// applies to the `Current` registers.
    ///
    /// This function relies on the ABI mapping implemented through the
    /// `get_reg!` macro.
    ///
    /// Requires the `Current` registers to be defined.
    #[inline]
    fn set_raw(&mut self, register: Register, new_value: Word) {
        let raw_regs = self.get_mut_regs(Current);
        match register {
            SysNum => get_reg!(raw_regs, SysNum) = new_value as _,
            SysArg(SysArg1) => get_reg!(raw_regs, SysArg1) = new_value as _,
            SysArg(SysArg2) => get_reg!(raw_regs, SysArg2) = new_value as _,
            SysArg(SysArg3) => get_reg!(raw_regs, SysArg3) = new_value as _,
            SysArg(SysArg4) => get_reg!(raw_regs, SysArg4) = new_value as _,
            SysArg(SysArg5) => get_reg!(raw_regs, SysArg5) = new_value as _,
            SysArg(SysArg6) => get_reg!(raw_regs, SysArg6) = new_value as _,
            SysResult => get_reg!(raw_regs, SysResult) = new_value as _,
            StackPointer => get_reg!(raw_regs, StackPointer) = new_value as _,
        };
    }

    /// Restore the current regs with the original ones. This function
    /// requires both `Current` and `Original` regs to be defined.
    ///
    /// Note that syscall return value will not be overwrite**
    #[inline]
    fn restore_regs(&mut self) {
        let original_regs = self.registers[Original as usize].unwrap(); // get a copy of original regs
        let current_regs = self.registers[Current as usize].as_mut().unwrap();

        macro_rules! restore {
            ($reg: ident) => {
                // In some architectures (such as arm and aarch64), modifying
                // the parameter registers results in modifying the system
                // call return value. We need to detect such problems and skip.
                if !std::ptr::eq(
                    &get_reg!(current_regs, $reg),
                    &get_reg!(current_regs, SysResult),
                ) {
                    get_reg!(current_regs, $reg) = get_reg!(original_regs, $reg);
                }
            };
        }
        restore!(SysNum);
        restore!(SysArg1);
        restore!(SysArg2);
        restore!(SysArg3);
        restore!(SysArg4);
        restore!(SysArg5);
        restore!(SysArg6);
        restore!(StackPointer);
        // Note that syscall return value register should not be restored.
    }

    #[inline]
    pub fn get_pid(&self) -> Pid {
        self.pid
    }

    #[inline]
    fn get_regs(&self, version: RegVersion) -> &RegisterSet {
        match self.registers[version as usize] {
            Some(ref regs) => regs,
            None => unreachable!(),
        }
    }

    #[inline]
    fn get_mut_regs(&mut self, version: RegVersion) -> &mut RegisterSet {
        match self.registers[version as usize] {
            Some(ref mut regs) => regs,
            None => unreachable!(),
        }
    }

    /// Little utility method to quickly retrieve the syscall number.
    #[inline]
    pub fn get_sys_num(&self, version: RegVersion) -> usize {
        self.get(version, SysNum) as usize
    }

    /// Little utility method to quickly modify the syscall number.
    #[inline]
    pub fn set_sys_num(&mut self, new_value: usize, justification: &'static str) {
        self.set(SysNum, new_value as Word, justification);
    }

    /// Little utility method to quickly void the syscall number.
    #[inline]
    pub fn cancel_syscall(&mut self, justification: &'static str) {
        self.set(SysNum, VOID, justification);
    }

    #[inline]
    pub fn set_restore_original_regs(&mut self, restore_original_regs: bool) {
        self.restore_original_regs = restore_original_regs;
    }

    /// Little utility method to quickly restore the original version
    /// of a register.
    ///
    /// Requires both `Original` and `Current` registers to be defined.
    #[inline]
    pub fn restore_original(&mut self, register: Register, justification: &'static str) {
        let original_value = self.get(Original, register);

        self.set(register, original_value, justification);
    }

    #[inline]
    fn display(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let current_regs = &self.registers[Current as usize].unwrap();

        write!(
            f,
            "(pid {}: syscall {} - args [{}, {}, {}, {}, {}, {}], result {}, stack-ptr {})",
            self.pid,
            get_reg!(current_regs, SysNum),
            get_reg!(current_regs, SysArg1),
            get_reg!(current_regs, SysArg2),
            get_reg!(current_regs, SysArg3),
            get_reg!(current_regs, SysArg4),
            get_reg!(current_regs, SysArg5),
            get_reg!(current_regs, SysArg6),
            get_reg!(current_regs, SysResult),
            get_reg!(current_regs, StackPointer),
        )
    }
}

impl fmt::Display for Registers {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.display(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::ffi::CString;
    use std::mem;

    use nix::unistd::{execvp, Pid};
    use sc::nr::{CLOCK_NANOSLEEP, NANOSLEEP};

    use crate::utils::tests::{fork_test, get_test_rootfs_path};

    #[test]
    fn test_regs_where_changed() {
        let mut regs = Registers::from(Pid::from_raw(-1), unsafe { mem::zeroed() });

        assert_eq!(false, regs.regs_were_changed);

        regs.set(SysNum, 123456, "");

        assert_eq!(true, regs.regs_were_changed);
        assert_eq!(123456, regs.get(Current, SysNum));
    }

    #[test]
    fn test_fetch_regs_should_fail_test() {
        let mut regs = Registers::new(Pid::from_raw(-1));

        assert!(regs.fetch_regs().is_err());
    }

    #[test]
    fn test_fetch_regs_test() {
        let rootfs_path = get_test_rootfs_path();

        fork_test(
            rootfs_path,
            // expecting a normal execution
            0,
            // parent
            |_, _| {
                // we stop on the first syscall;
                // the fact that no panic was sparked until now means that the regs were OK
                true
            },
            // child
            || {
                // calling the sleep function, which should call the NANOSLEEP syscall
                execvp(
                    &CString::new("/bin/sleep").unwrap(),
                    &[CString::new(".").unwrap(), CString::new("0").unwrap()],
                )
                .expect("failed execvp sleep");
            },
        );
    }

    #[test]
    /// Tests that `fetch_regs` works on a simple syscall;
    /// the test is a success if the NANOSLEEP syscall is detected (with its
    /// corresponding signum).
    fn test_fetch_regs_sysnum_sleep_test() {
        let rootfs_path = get_test_rootfs_path();

        fork_test(
            rootfs_path,
            // expecting a normal execution
            0,
            // parent
            |tracee, _| {
                // we only stop when the NANOSLEEP syscall is detected
                tracee.regs.get_sys_num(Current) == NANOSLEEP
                    || tracee.regs.get_sys_num(Current) == CLOCK_NANOSLEEP
            },
            // child
            || {
                // calling the sleep function, which should call the NANOSLEEP syscall
                execvp(
                    &CString::new("/bin/sleep").unwrap(),
                    &[CString::new(".").unwrap(), CString::new("0").unwrap()],
                )
                .expect("failed execvp sleep");
            },
        );
    }

    #[test]
    /// Tests that `push_regs` works by voiding the NANOSLEEP syscall.
    /// It fails if the syscall is not cancelled (and in this case it will wait
    /// for 9999 secs), or if the tracee returns abruptly.
    fn test_push_regs_void_sysnum_sleep_test() {
        let rootfs_path = get_test_rootfs_path();
        let mut sleep_exit = false;

        fork_test(
            rootfs_path,
            // expecting a normal execution
            0,
            // parent
            |tracee, _| {
                let sys_num = tracee.regs.get_sys_num(Current);
                if sys_num == NANOSLEEP || sys_num == CLOCK_NANOSLEEP {
                    // NANOSLEEP enter stage
                    tracee.regs.set_restore_original_regs(false);
                    tracee.regs.save_current_regs(Original);

                    // we cancel the sleep call by voiding it
                    tracee
                        .regs
                        .cancel_syscall("cancel sleep for push regs test");
                    tracee.regs.push_regs().expect("pushing regs");

                    // the new syscall will be nanosleep's exit (with a sys num equal to 0)
                    sleep_exit = true;
                } else if sleep_exit {
                    // NANOSLEEP exit stage
                    tracee.regs.set_restore_original_regs(true);
                    tracee.regs.set(SysResult, 0, "simulate successful sleep");
                    tracee.regs.push_regs().expect("pushing regs");
                    return true;
                }

                false
            },
            // child
            || {
                // calling the sleep function, which should call the NANOSLEEP syscall
                execvp(
                    &CString::new("/bin/sleep").unwrap(),
                    &[CString::new(".").unwrap(), CString::new("9999").unwrap()],
                )
                .expect("failed execvp sleep");
            },
        );
    }
}
