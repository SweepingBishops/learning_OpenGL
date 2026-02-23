mod window_init;
mod objects;
mod shaders;

use cgmath::{Deg, Matrix, Matrix4, Rad, perspective, vec3, InnerSpace, Point3, EuclideanSpace};
use glfw::{Action, Context, Key};
use std::ffi::CString;
use std::{mem, ptr};

fn main() {
    // ---------------- GLFW INIT ----------------
    let (mut glfw, mut window, events) = window_init::window_init();

    // ---------------- VERTEX DATA ----------------
    let vertices = objects::VERTICES;
    let indices = objects::INDICES;
    let edge_indices = objects::EDGE_INDICES;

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
    let vertex_shader_source = CString::new(shaders::VERTEX_SHADER_SOURCE).unwrap();
    let fragment_shader_source = CString::new(shaders::FRAGMENT_SHADER_SOURCE).unwrap();

    let shader_program;
    unsafe {
        shader_program = shaders::create_shader_program(vertex_shader_source, fragment_shader_source);
    }


    let model_loc;
    let view_loc;
    let proj_loc;
    let wireframe_loc;
    unsafe {
        model_loc = shaders::get_uniform_location(shader_program, "model");
        view_loc = shaders::get_uniform_location(shader_program, "view");
        proj_loc = shaders::get_uniform_location(shader_program, "projection");
        wireframe_loc = shaders::get_uniform_location(shader_program, "wireframe");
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
    const OMEGA_X: f32 = 1.5;
    const OMEGA_Y: f32 = 0.4;
    const OMEGA_Z: f32 = 2.0;

    // ---------------- RENDER LOOP ----------------
    while !window.should_close() {
        unsafe {
            gl::ClearColor(0.2, 0.3, 0.4, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);

            gl::UseProgram(shader_program);
            gl::BindVertexArray(vao);

            let time = glfw.get_time() as f32;
            let rot_x = Matrix4::from_angle_x(Rad(OMEGA_X * time));
            let rot_y = Matrix4::from_angle_y(Rad(OMEGA_Y * time));
            let rot_z = Matrix4::from_angle_z(Rad(OMEGA_Z * time));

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
