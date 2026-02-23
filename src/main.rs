// extern crate glfw;
// extern crate gl;

use glfw::{Action, Context, Key};
use std::ffi::CString;
use std::{ptr, mem};
use cgmath::{Matrix4, Rad, Matrix, vec3};

fn main() {
    // ---------------- GLFW INIT ----------------
    let mut glfw = glfw::init(glfw::fail_on_errors).unwrap();

    glfw.window_hint(glfw::WindowHint::ContextVersion(3, 3));
    glfw.window_hint(glfw::WindowHint::OpenGlProfile(
        glfw::OpenGlProfileHint::Core,
    ));

    let (mut window, events) = glfw
        .create_window(800, 800, "MyOpenGL", glfw::WindowMode::Windowed)
        .expect("Failed to create GLFW window");

    window.make_current();
    window.set_key_polling(true);
    window.set_framebuffer_size_polling(true);

    // ---------------- LOAD OPENGL ----------------
    gl::load_with(|symbol| {
        window
            .get_proc_address(symbol)
            .map(|f| f as *const _)
            .unwrap_or(ptr::null())
    });

    // unsafe {
    //     gl::Viewport(0, 0, 800, 600);
    // }
    glfw.set_swap_interval(glfw::SwapInterval::Sync(1));

    // ---------------- VERTEX DATA ----------------
    let vertices: [f32; 3*6] = [
    // positions        // colors

    // triangle 1
     1.0,  0.0, 0.0,    1.0, 0.0, 0.0, // top-left
    -0.5,  0.8660254, 0.0,    0.0, 1.0, 0.0, // top-right
    -0.5, -0.8660254, 0.0,    0.0, 0.0, 1.0, // bottom-left

    // triangle 2
    // -0.5, -0.5, 0.0,    0.0, 0.0, 1.0, // bottom-left
    //  0.5,  0.5, 0.0,    0.0, 1.0, 0.0, // top-right
    //  0.5, -0.5, 0.0,    1.0, 1.0, 0.0, // bottom-right
     ];


    let (mut vao, mut vbo) = (0, 0);

    unsafe {
        gl::GenVertexArrays(1, &mut vao);
        gl::GenBuffers(1, &mut vbo);

        gl::BindVertexArray(vao);

        gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
        gl::BufferData(
            gl::ARRAY_BUFFER,
            (vertices.len() * mem::size_of::<f32>()) as isize,
            vertices.as_ptr() as *const std::ffi::c_void,
            gl::STATIC_DRAW,
        );

        // position attribute
        gl::VertexAttribPointer(
            0,
            3,
            gl::FLOAT,
            gl::FALSE,
            (6 * mem::size_of::<f32>()) as i32,
            ptr::null(),
        );
        gl::EnableVertexAttribArray(0);

        // colour attribute
        gl::VertexAttribPointer(
            1,
            3,
            gl::FLOAT,
            gl::FALSE,
            (6 * mem::size_of::<f32>()) as i32,
            (3 * mem::size_of::<f32>()) as *const std::ffi::c_void,
        );
        gl::EnableVertexAttribArray(1);
    }

    // ---------------- SHADERS ----------------
    let vertex_shader_source = CString::new("
        #version 330 core
        layout (location = 0) in vec3 aPos;
        layout (location = 1) in vec3 aColor;

        out vec3 ourColor;

        uniform mat4 transform;

        void main() {
            gl_Position = transform * vec4(aPos, 1.0);
            ourColor = aColor;
        }
    ").unwrap();

    let fragment_shader_source = CString::new("
        #version 330 core
        in vec3 ourColor;
        out vec4 FragColor;

        void main() {
            FragColor = vec4(ourColor, 1.0);
        }
    ").unwrap();

    let shader_program;
    unsafe {
        let vertex_shader = gl::CreateShader(gl::VERTEX_SHADER);
        gl::ShaderSource(vertex_shader, 1, &vertex_shader_source.as_ptr(), ptr::null());
        gl::CompileShader(vertex_shader);

        let fragment_shader = gl::CreateShader(gl::FRAGMENT_SHADER);
        gl::ShaderSource(fragment_shader, 1, &fragment_shader_source.as_ptr(), ptr::null());
        gl::CompileShader(fragment_shader);

        shader_program = gl::CreateProgram();
        gl::AttachShader(shader_program, vertex_shader);
        gl::AttachShader(shader_program, fragment_shader);
        gl::LinkProgram(shader_program);


        gl::DeleteShader(vertex_shader);
        gl::DeleteShader(fragment_shader);
    }

    let transform_loc;
    unsafe {
        transform_loc = gl::GetUniformLocation(
            shader_program,
            CString::new("transform").unwrap().as_ptr()
        );
    }


    // ---------------- RENDER LOOP ----------------
    while !window.should_close() {
        unsafe {
            gl::ClearColor(0.2, 0.3, 0.4, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT);

            gl::UseProgram(shader_program);
            gl::BindVertexArray(vao);
            let time = glfw.get_time() as f32;
            let rotation = Matrix4::from_angle_z(Rad(time));
            let translate = Matrix4::from_translation(vec3(0.0, 0.0, 0.0));
            gl::UniformMatrix4fv(
                transform_loc,
                1,
                gl::FALSE,
                (rotation*translate).as_ptr(),
            );
            gl::DrawArrays(gl::TRIANGLES, 0, (vertices.len()/6) as i32);
        }

        window.swap_buffers();
        glfw.poll_events();

        for (_, event) in glfw::flush_messages(&events) {
            match event {
                glfw::WindowEvent::Key(Key::Escape, _, Action::Press, _) =>
                    window.set_should_close(true),

                glfw::WindowEvent::FramebufferSize(width, height) => {
                    unsafe {
                        gl::Viewport(0,0, width, height);
                    }
                },
                _ => {}
            }
        }
    }
}
