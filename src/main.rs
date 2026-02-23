extern crate glfw;
extern crate gl;

use glfw::{Action, Context, Key};

fn main() {
    let mut glfw = glfw::init(glfw::fail_on_errors).unwrap();

    // Tell GLFW what OpenGL version we want
    glfw.window_hint(glfw::WindowHint::ContextVersion(3, 3));
    glfw.window_hint(glfw::WindowHint::OpenGlProfile(
        glfw::OpenGlProfileHint::Core,
    ));

    let (mut window, events) = glfw
        .create_window(800, 600, "OpenGL Window", glfw::WindowMode::Windowed)
        .expect("Failed to create GLFW window");

    window.set_key_polling(true);
    window.make_current();

    // Load OpenGL functions
    gl::load_with(|symbol| {window.get_proc_address(symbol)
                            .map(|f| f as *const _)
                            .unwrap_or(std::ptr::null())
                  });

    // Enable vsync (optional but recommended)
    glfw.set_swap_interval(glfw::SwapInterval::Sync(1));

    //define_vertices();
    //link_shaders();

    while !window.should_close() {
        // ---- DRAW ----
        unsafe {
            gl::ClearColor(0.2, 0.3, 0.4, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT);
        }

        // Show the rendered image
        window.swap_buffers();

        // Process events
        glfw.poll_events();
        for (_, event) in glfw::flush_messages(&events) {
            handle_window_event(&mut window, event);
        }
    }
}

fn handle_window_event(window: &mut glfw::Window, event: glfw::WindowEvent) {
    match event {
        glfw::WindowEvent::Key(Key::Escape, _, Action::Press, _) => {
            window.set_should_close(true)
        }
        _ => {}
    }
}

// fn define_vertices() -> () {
//     let vertices: [f32; 9] =[
//         0.0, 0.5, 0.0,
//         -0.5, -0.5, 0.0,
//         0.5, -0.5, 0.0,
//     ];
// 
//     let (mut vao, mut vbo) = (0,0);
//     gl::GenVertexArrays(1, &mut vao);
//     gl::GenBuffers(1, &mut vbo);
//     gl::BindVertexArray(vao);
//     gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
// 
//     gl::BufferData(
//         gl::ARRAY_BUFFER,
//         3,
//         vertices.as_ptr(),
//         gl::STATIC_DRAW,
//     );
// 
//     gl::VertexAttribPointer(
//         0,
//         3,
//         gl::FLOAT,
//         gl::FALSE,
//         stride,
//         std::ptr::null(),
//     );
// 
//     gl::EnableVertexAttribArray(0);
// }

// fn link_shaders() -> () {
//     let shader_program = gl::CreateProgram();
//     gl::AttachShader();
//     gl::LinkProgram(shader_program);
// }
