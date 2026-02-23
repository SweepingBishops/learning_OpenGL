use std::ptr;
use glfw::Context;

pub fn window_init() -> (glfw::Glfw, glfw::PWindow, glfw::GlfwReceiver<(f64, glfw::WindowEvent)>) {
    let mut glfw = glfw::init(glfw::fail_on_errors).unwrap();

    glfw.window_hint(glfw::WindowHint::ContextVersion(3, 3));
    glfw.window_hint(glfw::WindowHint::OpenGlProfile(
        glfw::OpenGlProfileHint::Core,
    ));

    let (mut window, events) = glfw
        .create_window(1000, 1000, "MyOpenGL", glfw::WindowMode::Windowed)
        .expect("Failed to create GLFW window");

    window.make_current();
    window.set_size(1000, 1000); // Since tiling WMs don't give this initially
    window.set_key_polling(true);
    window.set_cursor_pos_polling(true);
    window.set_mouse_button_polling(true);
    window.set_framebuffer_size_polling(true);

    // ---------------- LOAD OPENGL ----------------
    gl::load_with(|symbol| {
        window
            .get_proc_address(symbol)
            .map(|f| f as *const _)
            .unwrap_or(ptr::null())
    });

    unsafe {
        gl::Viewport(0, 0, 1500, 1500);
        gl::Enable(gl::DEPTH_TEST);
        gl::Enable(gl::POLYGON_OFFSET_LINE);
    }
    glfw.set_swap_interval(glfw::SwapInterval::Sync(1));

    (glfw, window, events)
}
