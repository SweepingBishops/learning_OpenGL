// extern crate glfw;
// extern crate gl;

use cgmath::{Deg, Matrix, Matrix4, Rad, perspective, vec3, InnerSpace, Point3, EuclideanSpace};
use glfw::{Action, Context, Key};
use std::ffi::CString;
use std::{mem, ptr};

fn main() {
    // ---------------- GLFW INIT ----------------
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

    // ---------------- VERTEX DATA ----------------
    let vertices: [f32; 8 * 3] = [
        -0.5, -0.5, -0.5,   // 0
        0.5, -0.5, -0.5,    //1
        0.5, 0.5, -0.5,     //2
        -0.5, 0.5, -0.5,    //3
        -0.5, -0.5, 0.5,    //4
        0.5, -0.5, 0.5,     //5
        0.5, 0.5, 0.5,      //6
        -0.5, 0.5, 0.5,     //7
    ];

    let indices: [u32; 36] = [
        0, 1, 2,  2, 3, 0, // back
        4, 5, 6,  6, 7, 4, // front
        4, 0, 3,  3, 7, 4, // left
        1, 5, 6,  6, 2, 1, // right
        4, 5, 1,  1, 0, 4, // bottom
        3, 2, 6,  6, 7, 3, // top
    ];

    let edge_indices: [u32; 2 * 12] = [
        // 2 vertices for 12 edges
        0, 1,  1, 2,  2, 3,  3, 0, // bottom square
        4, 5,  5, 6,  6, 7,  7, 4, // top square
        0, 4,  1, 5,  2, 6,  3, 7, // vertical edges
    ];

    let (mut vao, mut vbo, mut ebo) = (0, 0, 0);
    let mut ebo_edges = 0;

    unsafe {
        gl::GenVertexArrays(1, &mut vao);
        gl::GenBuffers(1, &mut vbo);
        gl::GenBuffers(1, &mut ebo);
        gl::GenBuffers(1, &mut ebo_edges);

        gl::BindVertexArray(vao);

        // triangles
        gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, ebo);
        gl::BufferData(
            gl::ELEMENT_ARRAY_BUFFER,
            (indices.len() * mem::size_of::<u32>()) as isize,
            indices.as_ptr() as *const std::ffi::c_void,
            gl::STATIC_DRAW,
        );

        // cube edges
        gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, ebo_edges);
        gl::BufferData(
            gl::ELEMENT_ARRAY_BUFFER,
            (edge_indices.len() * mem::size_of::<u32>()) as isize,
            edge_indices.as_ptr() as *const std::ffi::c_void,
            gl::STATIC_DRAW,
        );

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
            (3 * mem::size_of::<f32>()) as i32,
            ptr::null(),
        );
        gl::EnableVertexAttribArray(0);

        // colour attribute
        // gl::VertexAttribPointer(
        //     1,
        //     3,
        //     gl::FLOAT,
        //     gl::FALSE,
        //     (6 * mem::size_of::<f32>()) as i32,
        //     (3 * mem::size_of::<f32>()) as *const std::ffi::c_void,
        // );
        // gl::EnableVertexAttribArray(1);
    }

    // ---------------- SHADERS ----------------
    let vertex_shader_source = CString::new(
        "
        #version 330 core
        layout (location = 0) in vec3 aPos;
        // layout (location = 1) in vec3 aColor;

        out vec3 ourColor;

        uniform mat4 model;
        uniform mat4 view;
        uniform mat4 projection;

        void main() {
            gl_Position = projection * view * model * vec4(aPos, 1.0);
            ourColor = aPos + 0.5;
        }
    "
    )
    .unwrap();

    let fragment_shader_source = CString::new(
        "
        #version 330 core
        in vec3 ourColor;
        out vec4 FragColor;

        uniform bool wireframe;

        void main() {
            if (wireframe)
                FragColor = vec4(0,0,0,1);
            else
                FragColor = vec4(ourColor, 1.0);
        }
    "
    )
    .unwrap();

    let shader_program;
    unsafe {
        let vertex_shader = gl::CreateShader(gl::VERTEX_SHADER);
        gl::ShaderSource(
            vertex_shader,
            1,
            &vertex_shader_source.as_ptr(),
            ptr::null(),
        );
        gl::CompileShader(vertex_shader);

        let fragment_shader = gl::CreateShader(gl::FRAGMENT_SHADER);
        gl::ShaderSource(
            fragment_shader,
            1,
            &fragment_shader_source.as_ptr(),
            ptr::null(),
        );
        gl::CompileShader(fragment_shader);

        shader_program = gl::CreateProgram();
        gl::AttachShader(shader_program, vertex_shader);
        gl::AttachShader(shader_program, fragment_shader);
        gl::LinkProgram(shader_program);

        gl::DeleteShader(vertex_shader);
        gl::DeleteShader(fragment_shader);
    }

    let model_loc;
    let view_loc;
    let proj_loc;
    let wireframe_loc;
    unsafe {
        model_loc = gl::GetUniformLocation(shader_program, CString::new("model").unwrap().as_ptr());
        view_loc = gl::GetUniformLocation(shader_program, CString::new("view").unwrap().as_ptr());
        proj_loc =
            gl::GetUniformLocation(shader_program, CString::new("projection").unwrap().as_ptr());
        wireframe_loc =
            gl::GetUniformLocation(shader_program, CString::new("wireframe").unwrap().as_ptr());
    }
    
    let mut camera_pos = vec3(0.0, 0.0, 3.0);
    let mut camera_front = vec3(0.0, 0.0, -1.0);
    let camera_up = vec3(0.0, 1.0, 0.0);
    let mut yaw = -90.0 as f32;
    let mut pitch = 0.0 as f32;
    let mut last_x = 0.0 as f32;
    let mut last_y = 0.0 as f32;
    let camera_speed = 0.1 as f32;
    let mut first_mouse = true;
    let mut looking = false;

    // ---------------- RENDER LOOP ----------------
    while !window.should_close() {
        unsafe {
            gl::ClearColor(0.2, 0.3, 0.4, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);

            gl::UseProgram(shader_program);
            gl::BindVertexArray(vao);
            let time = glfw.get_time() as f32;
            let rot_x = Matrix4::from_angle_x(Rad(1.5 * time));
            let rot_y = Matrix4::from_angle_y(Rad(0.4 * time));
            let rot_z = Matrix4::from_angle_z(Rad(2.0 * time));

            let (width, height) = window.get_framebuffer_size();
            let aspect = width as f32 / height as f32;

            let projection = perspective(Deg(45.0), aspect, 0.1, 100.0);


            // Camera movement
            if window.get_key(Key::W) == Action::Press {
                camera_pos += camera_speed*camera_front;
            }
            if window.get_key(Key::S) == Action::Press {
                camera_pos -= camera_speed*camera_front;
            }
            if window.get_key(Key::D) == Action::Press {
                camera_pos += camera_speed* camera_front.cross(camera_up).normalize();
            }
            if window.get_key(Key::A) == Action::Press {
                camera_pos -= camera_speed* camera_front.cross(camera_up).normalize();
            }

            let view = Matrix4::look_at_rh(
                Point3::from_vec(camera_pos),
                Point3::from_vec(camera_pos + camera_front),
                camera_up,
            );

            gl::UniformMatrix4fv(model_loc, 1, gl::FALSE, (rot_x * rot_y * rot_z).as_ptr());
            gl::UniformMatrix4fv(view_loc, 1, gl::FALSE, view.as_ptr());
            gl::UniformMatrix4fv(proj_loc, 1, gl::FALSE, projection.as_ptr());

            // push filled cube slightly backwards
            gl::PolygonOffset(1.0, 1.0);
            gl::PolygonMode(gl::FRONT_AND_BACK, gl::FILL);
            gl::Uniform1i(wireframe_loc, 0); // false
            gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, ebo); // contains vertices grouped into
            // triangles

            gl::DrawElements(
                gl::TRIANGLES,
                indices.len() as i32,
                gl::UNSIGNED_INT,
                ptr::null(),
            );

            // cube edges
            gl::Uniform1i(wireframe_loc, 1); //true
            gl::Disable(gl::POLYGON_OFFSET_LINE);
            gl::PolygonMode(gl::FRONT_AND_BACK, gl::LINE);
            gl::LineWidth(2.0);
            gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, ebo_edges); // contains vertices grouped
            // into edges

            gl::DrawElements(
                gl::LINES,
                indices.len() as i32,
                gl::UNSIGNED_INT,
                ptr::null(),
            );
        }

        window.swap_buffers();
        glfw.poll_events();

        for (_, event) in glfw::flush_messages(&events) {
            match event {
                //Close window
                glfw::WindowEvent::Key(Key::Escape, _, Action::Press, _) => {
                    window.set_should_close(true)
                }

                //Resize window
                glfw::WindowEvent::FramebufferSize(width, height) => unsafe {
                    gl::Viewport(0, 0, width, height);
                },

                //Mouse
                glfw::WindowEvent::MouseButton(glfw::MouseButtonLeft, action, _) => {
                    if action == Action::Press {
                        looking = true;
                        window.set_cursor_mode(glfw::CursorMode::Disabled);
                        first_mouse = true;
                    } else if action == Action::Release {
                        looking = false;
                        window.set_cursor_mode(glfw::CursorMode::Normal);
                    }
                },

                glfw::WindowEvent::CursorPos(xpos, ypos) => {
                    if !looking {continue;}

                    let xpos = xpos as f32;
                    let ypos = ypos as f32;

                    if first_mouse {
                        last_x = xpos;
                        last_y = ypos;
                        first_mouse = false;
                        continue;
                    }

                    let mut xoffset = xpos - last_x;
                    let mut yoffset = last_y - ypos;
                    last_x = xpos;
                    last_y = ypos;

                    let sensitivity = 0.1;
                    xoffset *= sensitivity;
                    yoffset *= sensitivity;

                    yaw += xoffset;
                    pitch += yoffset;

                    pitch = pitch.clamp(-89.0, 89.0);

                    let front = vec3(
                        yaw.to_radians().cos() * pitch.to_radians().cos(),
                        pitch.to_radians().sin(),
                        yaw.to_radians().sin() * pitch.to_radians().cos(),
                    );
                    camera_front = front.normalize();
                },
                _ => {}
            }
        }
    }
}
