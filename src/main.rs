mod window_init;
mod objects;
mod shaders;
mod textures;

use cgmath::{Deg, Matrix, Matrix4, Rad, perspective, vec3, vec4, InnerSpace, Point3, EuclideanSpace, One};
use glfw::{Action, Context, Key};
use std::ffi::CString;
use std::{mem, ptr};

fn main() {
    // ---------------- GLFW INIT ----------------
    let (mut glfw, mut window, events) = window_init::window_init();

    // ---------------- VERTEX DATA ----------------
    let vertices = objects::VERTICES;

    let (mut vao, mut vbo) = (0, 0);

    let size_of_f32 = mem::size_of::<f32>();
    let stride = 11 * size_of_f32 as i32;

    unsafe {
        gl::GenVertexArrays(1, &mut vao);
        gl::GenBuffers(1, &mut vbo);

        gl::BindVertexArray(vao);


        gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
        gl::BufferData(
            gl::ARRAY_BUFFER,
            (vertices.len() * size_of_f32) as isize,
            vertices.as_ptr() as *const std::ffi::c_void,
            gl::STATIC_DRAW,
        );


        // position attribute
        gl::VertexAttribPointer(
            0,
            3,
            gl::FLOAT,
            gl::FALSE,
            stride,
            ptr::null(),
        );
        gl::EnableVertexAttribArray(0);

        // normal attribute
        gl::VertexAttribPointer(
            1,
            3,
            gl::FLOAT,
            gl::FALSE,
            stride,
            (3 * size_of_f32) as *const std::ffi::c_void,
        );
        gl::EnableVertexAttribArray(1);

        // tangent attribute
        gl::VertexAttribPointer(
            2,
            3,
            gl::FLOAT,
            gl::FALSE,
            stride,
            (6 * size_of_f32) as *const std::ffi::c_void,
        );
        gl::EnableVertexAttribArray(2);

        // UV attribute (textures)
        gl::VertexAttribPointer(
            3,
            2,
            gl::FLOAT,
            gl::FALSE,
            stride,
            (9 * size_of_f32) as *const std::ffi::c_void,
        );
        gl::EnableVertexAttribArray(3);
    }

    // ---------------- SHADERS ----------------
    let vertex_shader_source = CString::new(shaders::VERTEX_SHADER_SOURCE).unwrap();
    let fragment_shader_source = CString::new(shaders::FRAGMENT_SHADER_SOURCE).unwrap();
    let lamp_shader_source = CString::new(shaders::LAMP_SHADER).unwrap();
    let lamp_fragment_shader_source = CString::new(shaders::LAMP_FRAGMENT_SHADER).unwrap();

    let shader_program;
    let lamp_program;
    let texture;
    let specular_map;
    let normal_map;

    unsafe {
        shader_program = shaders::create_shader_program(vertex_shader_source, fragment_shader_source);
        lamp_program = shaders::create_shader_program(lamp_shader_source, 
            lamp_fragment_shader_source);

        texture = textures::load_texture("assets/wood1/texture.jpg");
        specular_map = textures::load_texture("assets/wood1/specular.jpg");
        normal_map = textures::load_texture("assets/wood1/normal.jpg");
    }


    let model_loc;
    let view_loc;
    let proj_loc;
    let light_loc;
    let camera_loc;
    let light_color_loc;
    let texture_loc;
    let specular_loc;
    let normal_loc;
    let model_loc_lamp;
    let view_loc_lamp;
    let proj_loc_lamp;
    let light_color_loc_lamp;

    unsafe {
        model_loc = shaders::get_uniform_location(shader_program, "model");
        view_loc = shaders::get_uniform_location(shader_program, "view");
        proj_loc = shaders::get_uniform_location(shader_program, "projection");
        light_loc = shaders::get_uniform_location(shader_program, "lightPos");
        camera_loc = shaders::get_uniform_location(shader_program, "viewPos");
        light_color_loc = shaders::get_uniform_location(shader_program, "lightColor");
        //object_color_loc = shaders::get_uniform_location(shader_program, "objectColor");
        texture_loc = shaders::get_uniform_location(shader_program, "texture1");
        specular_loc = shaders::get_uniform_location(shader_program, "specularMap");
        normal_loc = shaders::get_uniform_location(shader_program, "normalMap");

        model_loc_lamp = shaders::get_uniform_location(lamp_program, "model");
        view_loc_lamp = shaders::get_uniform_location(lamp_program, "view");
        proj_loc_lamp = shaders::get_uniform_location(lamp_program, "projection");
        light_color_loc_lamp = shaders::get_uniform_location(lamp_program, "lightColor");
    }
    
    let light_pos = vec3(0.0,0.0,5.0);
    let light_color = vec4(2.0_f32,2.0,2.0,1.0);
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
    let mut move_forward = false;
    let mut move_backward = false;
    let mut move_right = false;
    let mut move_left = false;
    let mut move_up = false;
    let mut move_down = false;
    const OMEGA_X: f32 = 0.0;
    const OMEGA_Y: f32 = 0.1;
    const OMEGA_Z: f32 = 0.0;
    const BOUNCE_FREQ: f32 = 1.0;

    // ---------------- RENDER LOOP ----------------
    while !window.should_close() {
        unsafe {
            gl::ClearColor(0.05, 0.05, 0.05, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);

            gl::UseProgram(shader_program);
            gl::BindVertexArray(vao);
        }

        let time = glfw.get_time() as f32;
        let rot_x = Matrix4::from_angle_x(Rad(OMEGA_X * time));
        let rot_y = Matrix4::from_angle_y(Rad(OMEGA_Y * time));
        let rot_z = Matrix4::from_angle_z(Rad(OMEGA_Z * time));
        let height = 0.1* vec3(0.0, (BOUNCE_FREQ * time).sin() + 1.0, 0.0);
        let trans_x = Matrix4::from_translation(height);

        let (width, height) = window.get_framebuffer_size();
        let aspect = width as f32 / height as f32;

        let model = rot_x * rot_y * rot_z * trans_x;
        //let model = Matrix4::one();

        let projection = perspective(Deg(45.0), aspect, 0.1, 100.0);


        // Camera movement
        let right = camera_front.cross(camera_up).normalize();

        if move_forward { camera_pos += camera_speed * camera_front;}
        if move_backward { camera_pos -= camera_speed * camera_front;}
        if move_right { camera_pos += camera_speed * right;}
        if move_left { camera_pos -= camera_speed * right;}
        if move_up { camera_pos += camera_speed * camera_up;}
        if move_down { camera_pos -= camera_speed * camera_up;}

        let view = Matrix4::look_at_rh(
            Point3::from_vec(camera_pos),
            Point3::from_vec(camera_pos + camera_front),
            camera_up,
        );


        unsafe {
            gl::UniformMatrix4fv(model_loc, 1, gl::FALSE, model.as_ptr());
            gl::UniformMatrix4fv(view_loc, 1, gl::FALSE, view.as_ptr());
            gl::UniformMatrix4fv(proj_loc, 1, gl::FALSE, projection.as_ptr());
            gl::Uniform3f(light_loc, light_pos.x, light_pos.y, light_pos.z);
            gl::Uniform3f(camera_loc, camera_pos.x, camera_pos.y, camera_pos.z);
            gl::Uniform3f(light_color_loc, light_color.x.abs(), light_color.y.abs(), light_color.z.abs());

            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindTexture(gl::TEXTURE_2D, texture);
            gl::Uniform1i(texture_loc, 0);

            gl::ActiveTexture(gl::TEXTURE1);
            gl::BindTexture(gl::TEXTURE_2D, specular_map);
            gl::Uniform1i(specular_loc, 1);

            gl::ActiveTexture(gl::TEXTURE2);
            gl::BindTexture(gl::TEXTURE_2D, normal_map);
            gl::Uniform1i(normal_loc, 2);

            // triangles
            gl::DrawArrays(gl::TRIANGLES, 0, 36 as i32);

            let lamp_model = Matrix4::<f32>::from_translation(light_pos) * Matrix4::from_scale(0.2);

            gl::UseProgram(lamp_program);
            gl::BindVertexArray(vao);

            gl::UniformMatrix4fv(model_loc_lamp, 1, gl::FALSE, lamp_model.as_ptr());
            gl::UniformMatrix4fv(view_loc_lamp, 1, gl::FALSE, view.as_ptr());
            gl::UniformMatrix4fv(proj_loc_lamp, 1, gl::FALSE, projection.as_ptr());

            gl::Uniform3f(light_color_loc_lamp, light_color.x.abs(), light_color.y.abs(), light_color.z.abs());

            gl::DrawArrays(gl::TRIANGLES, 0, 36);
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

                // Camera movement
                glfw::WindowEvent::Key(Key::W, _, action, _) => move_forward = action != Action::Release,
                glfw::WindowEvent::Key(Key::S, _, action, _) => move_backward = action != Action::Release,
                glfw::WindowEvent::Key(Key::D, _, action, _) => move_right = action != Action::Release,
                glfw::WindowEvent::Key(Key::A, _, action, _) => move_left = action != Action::Release,
                glfw::WindowEvent::Key(Key::R, _, action, _) => move_up = action != Action::Release,
                glfw::WindowEvent::Key(Key::F, _, action, _) => move_down = action != Action::Release,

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
