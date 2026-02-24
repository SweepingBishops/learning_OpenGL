use std::{ptr, ffi::CString};
use gl::types::{GLuint, GLint, GLchar};


pub const VERTEX_SHADER_SOURCE: &str = 
    "#version 330 core
    layout (location = 0) in vec3 aPos;
    layout (location = 1) in vec3 aNormal;
    layout (location = 2) in vec2 aTexCoord;

    out vec3 FragPos;
    out vec3 Normal;
    out vec2 TexCoord;

    uniform mat4 model;
    uniform mat4 view;
    uniform mat4 projection;

    void main() {
        vec4 newPos = model * vec4(aPos, 1.0);
        gl_Position = projection * view * newPos;

        Normal = mat3(transpose(inverse(model))) * aNormal;
        FragPos = newPos.xyz;
        TexCoord = aTexCoord;
    }";

pub const FRAGMENT_SHADER_SOURCE: &str = 
    "#version 330 core
    in vec3 Normal;
    in vec3 FragPos;
    in vec2 TexCoord;
    out vec4 FragColor;

    uniform vec3 lightPos;
    uniform vec3 lightColor;
    // uniform vec3 objectColor;
    uniform vec3 viewPos;
    uniform sampler2D texture1;

    void main() {
        // ambient
        float ambientStrength = 0.2;
        vec3 ambient = ambientStrength * lightColor;

        // diffuse
        vec3 norm = normalize(Normal);
        vec3 lightDir = normalize(lightPos - FragPos);
        float diff = max( dot(norm, lightDir), 0.0);
        vec3 diffuse = diff * lightColor;

        // specular (Blinn)
        float specularStrength = 0.5;
        vec3 viewDir = normalize(viewPos - FragPos);
        vec3 halfwayDir = normalize(lightDir + viewDir);
        float spec = pow(max( dot(norm, halfwayDir), 0.0), 2.0);
        vec3 specular = specularStrength * spec * lightColor;

        vec3 lighting = ambient + diffuse + specular;
        vec3 texColor = texture(texture1, TexCoord).rgb;

        vec3 result = lighting*texColor;
        FragColor = vec4(result, 1.0);
        //FragColor = vec4(TexCoord, 0.0, 1.0) + 0.1*vec4(result, 0.0);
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
            check_shader_compile(vertex_shader, "Vertex_shader");

            let fragment_shader = gl::CreateShader(gl::FRAGMENT_SHADER);
            gl::ShaderSource(
                fragment_shader,
                1,
                &fragment_shader_source.as_ptr(),
                ptr::null(),
            );
            gl::CompileShader(fragment_shader);
            check_shader_compile(fragment_shader, "Fragment_shader");

            shader_program = gl::CreateProgram();
            gl::AttachShader(shader_program, vertex_shader);
            gl::AttachShader(shader_program, fragment_shader);
            gl::LinkProgram(shader_program);

            gl::DeleteShader(vertex_shader);
            gl::DeleteShader(fragment_shader);
        }

        println!("Shader program stored at: {}\n", shader_program);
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
