//! Terminal initialization and restoration functions.
//!
//! This module provides a set of convenience functions for initializing and restoring terminal
//! state when creating Ratatui applications. These functions handle the common setup and teardown
//! tasks required for terminal user interfaces.
//!
//! All functions in this module use the [`CrosstermBackend`] by default, which provides excellent
//! cross-platform compatibility and is the recommended backend for most applications. The
//! [`DefaultTerminal`] type alias encapsulates this choice, providing a ready-to-use terminal
//! configuration that works well across different operating systems. For more information about
//! backend choices and alternatives, see the [`backend`](`crate::backend`) module.
//!
//! Once you have initialized a terminal using the functions in this module, you can use it to
//! [draw the UI](`crate#drawing-the-ui`) and [handle events](`crate#handling-events`). For more
//! information about building widgets for your application, see the [`widgets`](`crate::widgets`)
//! module.
//!
//! **Note**: All functions and types in this module are re-exported at the crate root for
//! convenience, so you can call `ratatui::run()`, `ratatui::init()`, etc. instead of
//! `ratatui::init::run()`, `ratatui::init::init()`, etc.
//!
//! # Which function should I start with?
//!
//! Start with the simplest path that fits your application:
//!
//! 1. Use [`run`] for the normal case: Ratatui owns setup and cleanup around your application
//!    closure in fullscreen mode.
//! 2. Use [`run_with_options`] when you want automatic setup and cleanup with custom
//!    [`TerminalOptions`], such as inline or fixed viewports.
//! 3. Move to [`init`] / [`restore`] when you want explicit control over setup, teardown, or event
//!    loop structure.
//! 4. Use [`try_init`] / [`try_restore`] when you want the same control but need explicit error
//!    handling instead of panicking or printing cleanup failures.
//! 5. Use [`init_with_options`] / [`try_init_with_options`] when you need a custom
//!    [`TerminalOptions`] and manual control over setup and teardown.
//! 6. Construct [`Terminal`] manually only when these helpers do not match the backend or terminal
//!    lifecycle you need.
//!
//! # Available Types and Functions
//!
//! ## Types
//!
//! - [`DefaultTerminal`] - A type alias for `Terminal<CrosstermBackend<Stdout>>`, providing a
//!   reasonable default terminal configuration for most applications. All initialization functions
//!   return this type.
//!
//! ## Functions
//!
//! The module provides several related functions that handle different initialization scenarios:
//!
//! - [`run`] - Initializes a terminal, runs a closure, and automatically restores the terminal
//!   state. This is the simplest way to run a Ratatui application and handles all setup and cleanup
//!   automatically.
//! - [`run_with_options`] - Same as [`run`] but initializes the terminal with custom
//!   [`TerminalOptions`]. Enables raw mode but not alternate screen.
//! - [`init`] - Creates a terminal with reasonable defaults including alternate screen and raw
//!   mode. Panics on failure.
//! - [`try_init`] - Same as [`init`] but returns a `Result` instead of panicking.
//! - [`init_with_options`] - Creates a terminal with custom [`TerminalOptions`], enabling raw mode
//!   but not alternate screen. Panics on failure.
//! - [`try_init_with_options`] - Same as [`init_with_options`] but returns a `Result` instead of
//!   panicking.
//! - [`restore`] - Restores the terminal to its original state. Prints errors to stderr but does
//!   not panic.
//! - [`try_restore`] - Same as [`restore`] but returns a `Result` instead of printing errors.
//!
//! # Usage Guide
//!
//! Start with the normal fullscreen application path:
//!
//! ```rust,no_run
//! fn main() -> std::io::Result<()> {
//!     ratatui::run(|terminal| {
//!         loop {
//!             terminal.draw(|frame| frame.render_widget("Hello, world!", frame.area()))?;
//!             if crossterm::event::read()?.is_key_press() {
//!                 break Ok(());
//!             }
//!         }
//!     })
//! }
//! ```
//!
//! Then add resize-aware redraws to the event loop:
//!
//! ```rust,no_run
//! use crossterm::event::{self, Event, KeyCode, KeyEventKind};
//!
//! fn main() -> std::io::Result<()> {
//!     ratatui::run(|terminal| {
//!         loop {
//!             terminal.draw(|frame| {
//!                 frame.render_widget("Resize the terminal or press q to quit", frame.area());
//!             })?;
//!
//!             match event::read()? {
//!                 Event::Resize(_, _) => {
//!                     // The next `draw` pass re-renders the UI at the new size.
//!                 }
//!                 Event::Key(key)
//!                     if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') =>
//!                 {
//!                     break Ok(());
//!                 }
//!                 _ => {}
//!             }
//!         }
//!     })
//! }
//! ```
//!
//! Reach for [`init`] / [`restore`] when you want manual control over setup and teardown:
//!
//! ```rust,no_run
//! // Using init() - panics on failure
//! let mut terminal = ratatui::init();
//! // ... app logic ...
//! ratatui::restore();
//!
//! // Using try_init() - returns Result for custom error handling
//! let mut terminal = ratatui::try_init()?;
//! // ... app logic ...
//! ratatui::try_restore()?;
//! # Ok::<(), std::io::Error>(())
//! ```
//!
//! Use [`init_with_options`] when the UI should not use the normal fullscreen path, for example
//! for an inline UI that continues to share the terminal with earlier output:
//!
//! ```rust,no_run
//! use crossterm::event::{self, Event, KeyCode, KeyEventKind};
//! use ratatui::widgets::Widget;
//! use ratatui::{TerminalOptions, Viewport};
//!
//! let options = TerminalOptions {
//!     viewport: Viewport::Inline(10),
//! };
//!
//! let mut terminal = ratatui::init_with_options(options);
//!
//! terminal.insert_before(1, |buf| {
//!     "> Ready".render(buf.area, buf);
//! })?;
//!
//! loop {
//!     terminal.draw(|frame| {
//!         frame.render_widget("Inline UI lives below earlier terminal output", frame.area());
//!     })?;
//!
//!     if matches!(
//!         event::read()?,
//!         Event::Key(key)
//!             if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q')
//!     ) {
//!         break;
//!     }
//! }
//!
//! ratatui::restore();
//!
//! // Using try_init_with_options() - returns Result for custom error handling
//! let options = TerminalOptions {
//!     viewport: Viewport::Inline(10),
//! };
//! let mut terminal = ratatui::try_init_with_options(options)?;
//! terminal.draw(|frame| {
//!     frame.render_widget("Inline UI", frame.area());
//! })?;
//! ratatui::try_restore()?;
//! # Ok::<(), std::io::Error>(())
//! ```
//!
//! These higher-level helpers are the normal application path. Manual [`Terminal`] construction is
//! still available for custom backends and specialized integrations, but it is an advanced path.
//!
//! For cleanup, use [`restore`] in most cases where you want to attempt restoration but don't need
//! to handle errors (they are printed to stderr). Use [`try_restore`] when you need to handle
//! restoration errors, perhaps to retry or provide user feedback.
//!
//! Once you have a terminal set up, continue with the main loop to [draw the
//! UI](`crate#drawing-the-ui`) and [handle events](`crate#handling-events`). See the [main crate
//! documentation](`crate`) for comprehensive examples of complete applications.
//!
//! # Key Differences
//!
//! | Function | Alternate Screen | Raw Mode | Error Handling | Use Case |
//! |----------|------------------|----------|----------------|----------|
//! | [`run`] | ✓ | ✓ | Auto-cleanup | Simple apps |
//! | [`run_with_options`] | ✗ | ✓ | Auto-cleanup | Custom viewport apps |
//! | [`init`] | ✓ | ✓ | Panic | Standard full-screen apps |
//! | [`try_init`] | ✓ | ✓ | Result | Standard apps with error handling |
//! | [`init_with_options`] | ✗ | ✓ | Panic | Custom viewport apps |
//! | [`try_init_with_options`] | ✗ | ✓ | Result | Custom viewport with error handling |
//!
//! # Panic Hook
//!
//! All initialization functions install a panic hook that automatically restores the terminal
//! state before panicking. This ensures that even if your application panics, the terminal will
//! be left in a usable state.
//!
//! **Important**: Call the initialization functions *after* installing any other panic hooks to
//! ensure the terminal is restored before other hooks run.

use core::sync::atomic::{AtomicU8, Ordering};
use std::io::{self, Stdout, stdout};

use ratatui_core::terminal::{Terminal, TerminalOptions};
use ratatui_crossterm::CrosstermBackend;
use ratatui_crossterm::crossterm::execute;
use ratatui_crossterm::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};

/// Tracks whether [`try_restore`] should leave the alternate screen buffer.
///
/// The three states keep [`restore`] and [`try_restore`] backwards compatible for standalone
/// callers while avoiding spurious [`LeaveAlternateScreen`] sequences when the terminal was
/// initialized without the alternate screen or has already left it.
struct AlternateScreenState(AtomicU8);

impl AlternateScreenState {
    /// No `init*` helper has run yet; [`try_restore`] leaves the alternate screen to preserve
    /// backwards compatibility for standalone [`restore`] / [`try_restore`] callers.
    const UNMANAGED: u8 = 0;

    /// [`try_init`] entered the alternate screen and it has not been left yet.
    const ACTIVE: u8 = 1;

    /// The alternate screen is not active (either [`try_init_with_options`] was used, [`try_init`]
    /// has not entered it yet, or [`try_restore`] already left it).
    const INACTIVE: u8 = 2;

    const fn new() -> Self {
        Self(AtomicU8::new(Self::UNMANAGED))
    }

    fn mark_inactive(&self) {
        self.0.store(Self::INACTIVE, Ordering::SeqCst);
    }

    fn mark_active(&self) {
        self.0.store(Self::ACTIVE, Ordering::SeqCst);
    }

    fn restore(&self, leave_alternate_screen: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
        match self.0.load(Ordering::SeqCst) {
            Self::INACTIVE => Ok(()),
            Self::ACTIVE => {
                leave_alternate_screen()?;
                let _ = self.0.compare_exchange(
                    Self::ACTIVE,
                    Self::INACTIVE,
                    Ordering::SeqCst,
                    Ordering::SeqCst,
                );
                Ok(())
            }
            _ => leave_alternate_screen(),
        }
    }
}

static ALTERNATE_SCREEN_STATE: AlternateScreenState = AlternateScreenState::new();

/// A type alias for the default terminal type.
///
/// This is a [`Terminal`] using the [`CrosstermBackend`] which writes to [`Stdout`]. This is a
/// reasonable default for most applications. To use a different backend or output stream, instead
/// use [`Terminal`] and a [backend][`crate::backend`] of your choice directly.
pub type DefaultTerminal = Terminal<CrosstermBackend<Stdout>>;

/// Run a closure with a terminal initialized with reasonable defaults for most applications.
///
/// This function creates a new [`DefaultTerminal`] with [`init`] and then runs the given closure
/// with a mutable reference to the terminal. After the closure completes, the terminal is restored
/// to its original state with [`restore`].
///
/// This function is a convenience wrapper around [`init`] and [`restore`], and is useful for simple
/// applications that need a terminal with reasonable defaults for the entire lifetime of the
/// application.
///
/// See the [module-level documentation](mod@crate::init) for a comparison of all initialization
/// functions and guidance on when to use each one.
///
/// # Examples
///
/// A simple example where the app logic is contained in the closure:
///
/// ```rust,no_run
/// use crossterm::event;
///
/// fn main() -> Result<(), Box<dyn std::error::Error>> {
///     ratatui::run(|terminal| {
///         loop {
///             terminal.draw(|frame| frame.render_widget("Hello, world!", frame.area()))?;
///             if event::read()?.is_key_press() {
///                 break Ok(());
///             }
///         }
///     })
/// }
/// ```
///
/// A more complex example where the app logic is contained in a separate function:
///
/// ```rust,no_run
/// use crossterm::event;
///
/// type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
///
/// fn main() -> Result<()> {
///     ratatui::run(app)
/// }
///
/// fn app(terminal: &mut ratatui::DefaultTerminal) -> Result<()> {
///     const GREETING: &str = "Hello, world!";
///     loop {
///         terminal.draw(|frame| frame.render_widget(format!("{GREETING}"), frame.area()))?;
///         if matches!(event::read()?, event::Event::Key(_)) {
///             break Ok(());
///         }
///     }
/// }
/// ```
///
/// Once the app logic becomes more complex, it may be beneficial to move the app logic into a
/// separate struct. This allows the app logic to be split into multiple methods with each having
/// access to the state of the app. This can make the app logic easier to understand and maintain.
///
/// ```rust,no_run
/// use crossterm::event;
///
/// type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
///
/// fn main() -> Result<()> {
///     let mut app = App::new();
///     ratatui::run(|terminal| app.run(terminal))
/// }
///
/// struct App {
///     should_quit: bool,
///     name: String,
/// }
///
/// impl App {
///     fn new() -> Self {
///         Self {
///             should_quit: false,
///             name: "world".to_string(),
///         }
///     }
///
///     fn run(&mut self, terminal: &mut ratatui::DefaultTerminal) -> Result<()> {
///         while !self.should_quit {
///             terminal.draw(|frame| frame.render_widget("Hello, world!", frame.area()))?;
///             self.handle_events()?;
///         }
///         Ok(())
///     }
///
///     fn render(&mut self, frame: &mut ratatui::Frame) -> Result<()> {
///         let greeting = format!("Hello, {}!", self.name);
///         frame.render_widget(greeting, frame.area());
///         Ok(())
///     }
///
///     fn handle_events(&mut self) -> Result<()> {
///         if event::read()?.is_key_press() {
///             self.should_quit = true;
///         }
///         Ok(())
///     }
/// }
/// ```
pub fn run<F, R>(f: F) -> R
where
    F: FnOnce(&mut DefaultTerminal) -> R,
{
    run_terminal(init(), f, restore)
}

/// Run a closure with a terminal initialized with the given options.
///
/// This function creates a new [`DefaultTerminal`] with [`init_with_options`] and then runs the
/// given closure with a mutable reference to the terminal. After the closure completes, the
/// terminal is restored to its original state with [`restore`].
///
/// Unlike [`run`], this function does not enter the alternate screen buffer as this may not be
/// desired in all cases (such as inline or fixed viewports). If you need the alternate screen
/// buffer, you should enable it manually after the closure starts or use [`run`].
///
/// In particular, `run_with_options(TerminalOptions::default(), f)` is **not** equivalent to
/// `run(f)`: despite using the default fullscreen viewport, it does not enter the alternate screen
/// buffer. Use [`run`] for the normal fullscreen setup.
///
/// See the [module-level documentation](mod@crate::init) for a comparison of all initialization
/// functions and guidance on when to use each one.
///
/// # Panics
///
/// This function will panic if initializing the terminal fails.
///
/// # Examples
///
/// Running an application with an inline viewport:
///
/// ```rust,no_run
/// use crossterm::event::{self, Event, KeyCode, KeyEventKind};
/// use ratatui::{TerminalOptions, Viewport};
///
/// fn main() -> std::io::Result<()> {
///     let options = TerminalOptions {
///         viewport: Viewport::Inline(8),
///     };
///     ratatui::run_with_options(options, |terminal| {
///         loop {
///             terminal.draw(|frame| {
///                 frame.render_widget("Hello from inline!", frame.area());
///             })?;
///             if matches!(
///                 event::read()?,
///                 Event::Key(key)
///                     if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q')
///             ) {
///                 break Ok(());
///             }
///         }
///     })
/// }
/// ```
pub fn run_with_options<F, R>(options: TerminalOptions, f: F) -> R
where
    F: FnOnce(&mut DefaultTerminal) -> R,
{
    run_terminal(init_with_options(options), f, restore)
}

fn run_terminal<T, F, R, C>(mut terminal: T, f: F, cleanup: C) -> R
where
    F: FnOnce(&mut T) -> R,
    C: FnOnce(),
{
    let result = f(&mut terminal);
    cleanup();
    result
}

/// Initialize a terminal with reasonable defaults for most applications.
///
/// This will create a new [`DefaultTerminal`] and initialize it with the following defaults:
///
/// - Backend: [`CrosstermBackend`] writing to [`Stdout`]
/// - Raw mode is enabled
/// - Alternate screen buffer enabled
/// - A panic hook is installed that restores the terminal before panicking. Ensure that this method
///   is called after any other panic hooks that may be installed to ensure that the terminal is
///   restored before those hooks are called.
///
/// For more control over the terminal initialization, use [`Terminal::new`] or
/// [`Terminal::with_options`].
///
/// Ensure that this method is called *after* your app installs any other panic hooks to ensure the
/// terminal is restored before the other hooks are called.
///
/// Generally, use this function instead of [`try_init`] to ensure that the terminal is restored
/// correctly if any of the initialization steps fail. If you need to handle the error yourself, use
/// [`try_init`] instead.
///
/// See the [module-level documentation](mod@crate::init) for a comparison of all initialization
/// functions and guidance on when to use each one.
///
/// # Panics
///
/// This function will panic if any of the following steps fail:
///
/// - Enabling raw mode
/// - Entering the alternate screen buffer
/// - Creating the terminal fails due to being unable to calculate the terminal size
///
/// # Examples
///
/// ```rust,no_run
/// let terminal = ratatui::init();
/// ```
pub fn init() -> DefaultTerminal {
    try_init().expect("failed to initialize terminal")
}

/// Try to initialize a terminal using reasonable defaults for most applications.
///
/// This function will attempt to create a [`DefaultTerminal`] and initialize it with the following
/// defaults:
///
/// - Raw mode is enabled
/// - Alternate screen buffer enabled
/// - A panic hook is installed that restores the terminal before panicking.
/// - A [`Terminal`] is created using [`CrosstermBackend`] writing to [`Stdout`]
///
/// If any of these steps fail, the error is returned.
///
/// Ensure that this method is called *after* your app installs any other panic hooks to ensure the
/// terminal is restored before the other hooks are called.
///
/// Generally, you should use [`init`] instead of this function, as the panic hook installed by this
/// function will ensure that any failures during initialization will restore the terminal before
/// panicking. This function is provided for cases where you need to handle the error yourself.
///
/// See the [module-level documentation](mod@crate::init) for a comparison of all initialization
/// functions and guidance on when to use each one.
///
/// # Examples
///
/// ```no_run
/// let terminal = ratatui::try_init()?;
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn try_init() -> io::Result<DefaultTerminal> {
    try_init_with(
        &ALTERNATE_SCREEN_STATE,
        set_panic_hook,
        enable_raw_mode,
        || execute!(stdout(), EnterAlternateScreen),
        || Terminal::new(CrosstermBackend::new(stdout())),
    )
}

fn try_init_with<T>(
    alternate_screen: &AlternateScreenState,
    install_panic_hook: impl FnOnce(),
    enable_raw: impl FnOnce() -> io::Result<()>,
    enter_alternate_screen: impl FnOnce() -> io::Result<()>,
    create_terminal: impl FnOnce() -> io::Result<T>,
) -> io::Result<T> {
    alternate_screen.mark_inactive();
    install_panic_hook();
    enable_raw()?;
    enter_alternate_screen()?;
    alternate_screen.mark_active();
    create_terminal()
}

/// Initialize a terminal with the given options and reasonable defaults.
///
/// This function allows the caller to specify a custom [`Viewport`] via the [`TerminalOptions`]. It
/// will create a new [`DefaultTerminal`] and initialize it with the given options and the following
/// defaults:
///
/// [`Viewport`]: crate::Viewport
///
/// - Raw mode is enabled
/// - A panic hook is installed that restores the terminal before panicking.
///
/// Unlike [`init`], this function does not enter the alternate screen buffer as this may not be
/// desired in all cases, and [`restore`] / [`try_restore`] (including the installed panic hook)
/// will not leave the alternate screen buffer either. If you need the alternate screen buffer,
/// you should enable and leave it manually after calling this function.
///
/// For more control over the terminal initialization, use [`Terminal::with_options`].
///
/// Ensure that this method is called *after* your app installs any other panic hooks to ensure the
/// terminal is restored before the other hooks are called.
///
/// Generally, use this function instead of [`try_init_with_options`] to ensure that the terminal is
/// restored correctly if any of the initialization steps fail. If you need to handle the error
/// yourself, use [`try_init_with_options`] instead.
///
/// See the [module-level documentation](mod@crate::init) for a comparison of all initialization
/// functions and guidance on when to use each one.
///
/// # Panics
///
/// This function will panic if any of the following steps fail:
///
/// - Enabling raw mode
/// - Creating the terminal fails due to being unable to calculate the terminal size
///
/// # Examples
///
/// ```rust,no_run
/// use ratatui::{TerminalOptions, Viewport};
///
/// let options = TerminalOptions {
///     viewport: Viewport::Inline(5),
/// };
/// let terminal = ratatui::init_with_options(options);
/// ```
pub fn init_with_options(options: TerminalOptions) -> DefaultTerminal {
    try_init_with_options(options).expect("failed to initialize terminal")
}

/// Try to initialize a terminal with the given options and reasonable defaults.
///
/// This function allows the caller to specify a custom [`Viewport`] via the [`TerminalOptions`]. It
/// will attempt to create a [`DefaultTerminal`] and initialize it with the given options and the
/// following defaults:
///
/// [`Viewport`]: crate::Viewport
///
/// - Raw mode is enabled
/// - A panic hook is installed that restores the terminal before panicking.
///
/// Unlike [`try_init`], this function does not enter the alternate screen buffer as this may not be
/// desired in all cases, and [`restore`] / [`try_restore`] (including the installed panic hook)
/// will not leave the alternate screen buffer either. If you need the alternate screen buffer,
/// you should enable and leave it manually after calling this function.
///
/// If any of these steps fail, the error is returned.
///
/// Ensure that this method is called *after* your app installs any other panic hooks to ensure the
/// terminal is restored before the other hooks are called.
///
/// Generally, you should use [`init_with_options`] instead of this function, as the panic hook
/// installed by this function will ensure that any failures during initialization will restore the
/// terminal before panicking. This function is provided for cases where you need to handle the
/// error yourself.
///
/// See the [module-level documentation](mod@crate::init) for a comparison of all initialization
/// functions and guidance on when to use each one.
///
/// # Examples
///
/// ```no_run
/// use ratatui::{TerminalOptions, Viewport};
///
/// let options = TerminalOptions {
///     viewport: Viewport::Inline(5),
/// };
/// let terminal = ratatui::try_init_with_options(options)?;
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn try_init_with_options(options: TerminalOptions) -> io::Result<DefaultTerminal> {
    try_init_with_options_with(
        &ALTERNATE_SCREEN_STATE,
        set_panic_hook,
        enable_raw_mode,
        || Terminal::with_options(CrosstermBackend::new(stdout()), options),
    )
}

fn try_init_with_options_with<T>(
    alternate_screen: &AlternateScreenState,
    install_panic_hook: impl FnOnce(),
    enable_raw: impl FnOnce() -> io::Result<()>,
    create_terminal: impl FnOnce() -> io::Result<T>,
) -> io::Result<T> {
    alternate_screen.mark_inactive();
    install_panic_hook();
    enable_raw()?;
    create_terminal()
}

/// Restores the terminal to its original state.
///
/// This function should be called before the program exits to ensure that the terminal is
/// restored to its original state.
///
/// This function will attempt to restore the terminal to its original state by performing the
/// following steps:
///
/// 1. Raw mode is disabled.
/// 2. The alternate screen buffer is left, unless the terminal was initialized without it (for
///    example via [`init_with_options`] or [`try_init_with_options`]) or it has already been left.
///
/// If either of these steps fail, the error is printed to stderr and ignored.
///
/// Use this function over [`try_restore`] when you don't need to handle the error yourself, as
/// ignoring the error is generally the correct behavior when cleaning up before exiting. If you
/// need to handle the error yourself, use [`try_restore`] instead.
///
/// See the [module-level documentation](mod@crate::init) for a comparison of all initialization
/// functions and guidance on when to use each one.
///
/// # Examples
///
/// ```rust,no_run
/// ratatui::restore();
/// ```
pub fn restore() {
    if let Err(err) = try_restore() {
        // There's not much we can do if restoring the terminal fails, so we just print the error
        std::eprintln!("Failed to restore terminal: {err}");
    }
}

/// Restore the terminal to its original state.
///
/// This function will attempt to restore the terminal to its original state by performing the
/// following steps:
///
/// 1. Raw mode is disabled.
/// 2. The alternate screen buffer is left, unless the terminal was initialized without it (for
///    example via [`init_with_options`] or [`try_init_with_options`]) or it has already been left.
///
/// If either of these steps fail, the error is returned.
///
/// Use [`restore`] instead of this function when you don't need to handle the error yourself, as
/// ignoring the error is generally the correct behavior when cleaning up before exiting. If you
/// need to handle the error yourself, use this function instead.
///
/// See the [module-level documentation](mod@crate::init) for a comparison of all initialization
/// functions and guidance on when to use each one.
///
/// # Examples
///
/// ```no_run
/// ratatui::try_restore()?;
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn try_restore() -> io::Result<()> {
    try_restore_with(&ALTERNATE_SCREEN_STATE, disable_raw_mode, || {
        execute!(stdout(), LeaveAlternateScreen)
    })
}

fn try_restore_with(
    alternate_screen: &AlternateScreenState,
    disable_raw: impl FnOnce() -> io::Result<()>,
    leave_alternate_screen: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    // disabling raw mode first is important as it has more side effects than leaving the alternate
    // screen buffer
    disable_raw()?;
    alternate_screen.restore(leave_alternate_screen)
}

/// Sets a panic hook that restores the terminal before panicking.
///
/// Replaces the panic hook with a one that will restore the terminal state before calling the
/// original panic hook. This ensures that the terminal is left in a good state when a panic occurs.
fn set_panic_hook() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(alloc::boxed::Box::new(move |info| {
        restore();
        hook(info);
    }));
}

#[cfg(test)]
mod tests {
    use core::cell::Cell;
    use std::io;

    use super::{
        AlternateScreenState, run_terminal, try_init_with, try_init_with_options_with,
        try_restore_with,
    };

    #[test]
    fn run_terminal_runs_closure_then_cleanup_and_returns_result() {
        let closure_ran = Cell::new(false);
        let cleanup_ran = Cell::new(false);

        let result = run_terminal(
            (),
            |()| {
                assert!(!cleanup_ran.get());
                closure_ran.set(true);
                42
            },
            || {
                assert!(closure_ran.get());
                cleanup_ran.set(true);
            },
        );

        assert_eq!(result, 42);
        assert!(cleanup_ran.get());
    }

    #[test]
    fn run_terminal_cleans_up_after_error_result() {
        let cleanup_ran = Cell::new(false);

        let result = run_terminal((), |()| Err::<(), _>("error"), || cleanup_ran.set(true));

        assert_eq!(result, Err("error"));
        assert!(cleanup_ran.get());
    }

    #[test]
    fn try_init_with_options_restore_disables_raw_mode_without_leaving_alternate_screen() {
        let state = AlternateScreenState::new();
        let hook_installed = Cell::new(false);
        let raw_enabled = Cell::new(false);
        let raw_disabled = Cell::new(false);
        let left_alternate_screen = Cell::new(false);

        let result = try_init_with_options_with(
            &state,
            || hook_installed.set(true),
            || {
                raw_enabled.set(true);
                Ok(())
            },
            || Ok(()),
        );

        assert!(result.is_ok());
        assert!(hook_installed.get());
        assert!(raw_enabled.get());

        let restore_result = try_restore_with(
            &state,
            || {
                raw_disabled.set(true);
                Ok(())
            },
            || {
                left_alternate_screen.set(true);
                Ok(())
            },
        );

        assert!(restore_result.is_ok());
        assert!(raw_disabled.get());
        assert!(!left_alternate_screen.get());
    }

    #[test]
    fn try_init_restore_disables_raw_mode_and_leaves_alternate_screen_once() {
        let state = AlternateScreenState::new();
        let entered_alternate_screen = Cell::new(false);
        let raw_disabled_count = Cell::new(0);
        let left_alternate_screen_count = Cell::new(0);

        let result = try_init_with(
            &state,
            || {},
            || Ok(()),
            || {
                entered_alternate_screen.set(true);
                Ok(())
            },
            || Ok(()),
        );

        assert!(result.is_ok());
        assert!(entered_alternate_screen.get());

        for _ in 0..2 {
            let restore_result = try_restore_with(
                &state,
                || {
                    raw_disabled_count.set(raw_disabled_count.get() + 1);
                    Ok(())
                },
                || {
                    left_alternate_screen_count.set(left_alternate_screen_count.get() + 1);
                    Ok(())
                },
            );
            assert!(restore_result.is_ok());
        }

        assert_eq!(raw_disabled_count.get(), 2);
        assert_eq!(left_alternate_screen_count.get(), 1);
    }

    #[test]
    fn try_init_failure_before_entering_alternate_screen_does_not_leave_it() {
        let state = AlternateScreenState::new();
        let raw_disabled = Cell::new(false);
        let left_alternate_screen = Cell::new(false);

        let result = try_init_with(
            &state,
            || {},
            || Ok(()),
            || Err(io::Error::other("enter alternate screen failed")),
            || Ok(()),
        );

        assert!(result.is_err());

        // Simulates the panic hook running after `init()` panics on `EnterAlternateScreen` failure.
        let restore_result = try_restore_with(
            &state,
            || {
                raw_disabled.set(true);
                Ok(())
            },
            || {
                left_alternate_screen.set(true);
                Ok(())
            },
        );

        assert!(restore_result.is_ok());
        assert!(raw_disabled.get());
        assert!(!left_alternate_screen.get());
    }

    #[test]
    fn try_init_failure_after_entering_alternate_screen_leaves_it() {
        let state = AlternateScreenState::new();
        let raw_disabled = Cell::new(false);
        let left_alternate_screen = Cell::new(false);

        let result = try_init_with::<()>(
            &state,
            || {},
            || Ok(()),
            || Ok(()),
            || Err(io::Error::other("terminal creation failed")),
        );

        assert!(result.is_err());

        // Simulates the panic hook running after `init()` panics on `Terminal::new` failure.
        let restore_result = try_restore_with(
            &state,
            || {
                raw_disabled.set(true);
                Ok(())
            },
            || {
                left_alternate_screen.set(true);
                Ok(())
            },
        );

        assert!(restore_result.is_ok());
        assert!(raw_disabled.get());
        assert!(left_alternate_screen.get());
    }

    #[test]
    fn standalone_try_restore_leaves_alternate_screen() {
        let state = AlternateScreenState::new();
        let raw_disabled_count = Cell::new(0);
        let left_alternate_screen_count = Cell::new(0);

        for _ in 0..2 {
            let restore_result = try_restore_with(
                &state,
                || {
                    raw_disabled_count.set(raw_disabled_count.get() + 1);
                    Ok(())
                },
                || {
                    left_alternate_screen_count.set(left_alternate_screen_count.get() + 1);
                    Ok(())
                },
            );
            assert!(restore_result.is_ok());
        }

        assert_eq!(raw_disabled_count.get(), 2);
        assert_eq!(left_alternate_screen_count.get(), 2);
    }

    #[test]
    fn try_restore_retries_leaving_alternate_screen_after_error() {
        let state = AlternateScreenState::new();
        let left_attempts = Cell::new(0);

        assert!(try_init_with(&state, || {}, || Ok(()), || Ok(()), || Ok(())).is_ok());

        let first = try_restore_with(
            &state,
            || Ok(()),
            || {
                left_attempts.set(left_attempts.get() + 1);
                Err(io::Error::other("leave failed"))
            },
        );
        assert!(first.is_err());

        let second = try_restore_with(
            &state,
            || Ok(()),
            || {
                left_attempts.set(left_attempts.get() + 1);
                Ok(())
            },
        );
        assert!(second.is_ok());

        let third = try_restore_with(
            &state,
            || Ok(()),
            || {
                left_attempts.set(left_attempts.get() + 1);
                Ok(())
            },
        );
        assert!(third.is_ok());
        assert_eq!(left_attempts.get(), 2);
    }

    #[test]
    fn init_then_init_with_options_does_not_leave_alternate_screen() {
        let state = AlternateScreenState::new();
        let left_alternate_screen_count = Cell::new(0);

        assert!(try_init_with(&state, || {}, || Ok(()), || Ok(()), || Ok(())).is_ok());
        assert!(
            try_restore_with(
                &state,
                || Ok(()),
                || {
                    left_alternate_screen_count.set(left_alternate_screen_count.get() + 1);
                    Ok(())
                },
            )
            .is_ok()
        );
        assert_eq!(left_alternate_screen_count.get(), 1);

        assert!(try_init_with_options_with(&state, || {}, || Ok(()), || Ok(())).is_ok());
        // Simulates chained panic hooks from both `init()` and `init_with_options()`.
        for _ in 0..2 {
            assert!(
                try_restore_with(
                    &state,
                    || Ok(()),
                    || {
                        left_alternate_screen_count.set(left_alternate_screen_count.get() + 1);
                        Ok(())
                    },
                )
                .is_ok()
            );
        }
        assert_eq!(left_alternate_screen_count.get(), 1);
    }
}
