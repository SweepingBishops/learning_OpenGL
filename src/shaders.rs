use std::{ptr, ffi::CString};
use gl::types::{GLuint, GLint, GLchar};


pub const VERTEX_SHADER_SOURCE: &str = 
    "#version 330 core
    layout (location = 0) in vec3 aPos;
    // layout (location = 1) in vec3 aColor;

    out vec3 ourColor;

    uniform mat4 model;
    uniform mat4 view;
    uniform mat4 projection;

    void main() {
        gl_Position = projection * view * model * vec4(aPos, 1.0);
        ourColor = aPos + 0.5;
    }";

pub const FRAGMENT_SHADER_SOURCE: &str = 
    "#version 330 core
    in vec3 ourColor;
    out vec4 FragColor;

    uniform bool wireframe;

    void main() {
        if (wireframe)
            FragColor = vec4(0,0,0,1);
        else
            FragColor = vec4(ourColor, 1.0);
    }";

unsafe fn check_shader_compile(shader: GLuint, name: &str) {
    let mut success = gl::FALSE as GLint;
    unsafe {
    gl::GetShaderiv(shader, gl::COMPILE_STATUS, &mut success);
    }

    let error;
    if success != gl::TRUE as GLint {
        let mut len = 0;
        unsafe {
        gl::GetShaderiv(shader, gl::INFO_LOG_LENGTH, &mut len);
        
        error = CString::from_vec_unchecked(vec![b' '; len as usize]);
        gl::GetShaderInfoLog(
            shader,
            len,
            ptr::null_mut(),
            error.as_ptr() as *mut GLchar,
        );
        }

        println!("Shader compile error in {}:", name);
        println!("{}", error.to_string_lossy());
    } else {
        println!("{} compiled successfully.", name);
    }

}


pub unsafe fn create_shader_program(
    vertex_shader_source: CString,
    fragment_shader_source: CString
    ) -> GLuint {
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
            check_shader_compile(vertex_shader, "vertex_shader");

            let fragment_shader = gl::CreateShader(gl::FRAGMENT_SHADER);
            gl::ShaderSource(
                fragment_shader,
                1,
                &fragment_shader_source.as_ptr(),
                ptr::null(),
            );
            gl::CompileShader(fragment_shader);
            check_shader_compile(fragment_shader, "fragment_shader");

            shader_program = gl::CreateProgram();
            gl::AttachShader(shader_program, vertex_shader);
            gl::AttachShader(shader_program, fragment_shader);
            gl::LinkProgram(shader_program);

            gl::DeleteShader(vertex_shader);
            gl::DeleteShader(fragment_shader);
        }

        println!("shader program stored at: {}", shader_program);
        shader_program
}

pub unsafe fn get_uniform_location(shader_program: GLuint, variable: &str) -> GLint {
    let c_var = CString::new(variable).unwrap();
    let variable_ptr = c_var.as_ptr();
    let variable_location;
    unsafe {
        variable_location = gl::GetUniformLocation(shader_program, variable_ptr);
    }

    if variable_location == -1 {
        println!("ERROR: Uniform '{:?}' not found", variable);
    } else {
        println!("Uniform variable '{variable}' stored at: {variable_location}");
    }

    variable_location
}
