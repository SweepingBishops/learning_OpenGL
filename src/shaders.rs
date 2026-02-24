use std::{ptr, ffi::CString};
use gl::types::{GLuint, GLint, GLchar};


pub const VERTEX_SHADER_SOURCE: &str = 
    "#version 330 core
    layout (location = 0) in vec3 aPos;
    layout (location = 1) in vec3 aNormal;
    layout (location = 2) in vec3 aTangent;
    layout (location = 3) in vec2 aTexCoord;

    out vec3 FragPos;
    // out vec3 Normal;
    out mat3 TBN;
    out vec2 TexCoord;

    uniform mat4 model;
    uniform mat4 view;
    uniform mat4 projection;

    void main() {
        vec4 newPos = model * vec4(aPos, 1.0);
        gl_Position = projection * view * newPos;

        vec3 T = normalize(mat3(model) * aTangent);
        vec3 N = normalize(mat3(model) * aNormal);
        vec3 B = cross(N, T);

        // Normal = mat3(transpose(inverse(model))) * aNormal;
        FragPos = newPos.xyz;
        TexCoord = aTexCoord;
        TBN = mat3(T, B, N);
    }";

pub const FRAGMENT_SHADER_SOURCE: &str = "
    #version 330 core
    // in vec3 Normal;
    in vec3 FragPos;
    in mat3 TBN;
    in vec2 TexCoord;
    out vec4 FragColor;

    uniform vec3 lightPos;
    uniform vec3 lightColor;
    uniform vec3 viewPos;

    uniform sampler2D texture1;
    uniform sampler2D specularMap;
    uniform sampler2D normalMap;

    void main() {
        vec3 texColor = texture(texture1, TexCoord).rgb;
        vec3 normalTex = texture(normalMap, TexCoord).rgb;
        normalTex = normalTex * 2.0 - 1.0;  // to convert range 0..1 to -1..1
        vec3 norm = normalize(TBN * normalTex);
        vec3 spec_val = texture(specularMap, TexCoord).rgb;

        // ambient
        float ambientStrength = 0.2;
        vec3 ambient = ambientStrength * texColor * lightColor;

        // diffuse
        vec3 lightVec = lightPos - FragPos;
        float distance = length(lightVec);
        vec3 lightDir = normalize(lightVec);

        float diff = max( dot(norm, lightDir), 0.0);
        vec3 diffuse = diff * texColor * lightColor;

        // specular (Blinn)
        vec3 viewLen = viewPos - FragPos;
        vec3 viewDir = normalize(viewLen);
        vec3 halfwayDir = normalize(lightDir + viewDir);
        float spec = pow(max( dot(norm, halfwayDir), 0.0), 8.0);
        vec3 specular =  spec * spec_val * lightColor;

        vec3 lighting = ambient + diffuse + specular;

        vec3 result = lighting*texColor;
        FragColor = vec4(result, 1.0);
    }";

pub const LAMP_SHADER: &str = "
    #version 330 core
    layout (location = 0) in vec3 aPos;

    uniform mat4 model;
    uniform mat4 view;
    uniform mat4 projection;

    void main() {
    gl_Position = projection * view * model * vec4(aPos, 1.0);
    }";

pub const LAMP_FRAGMENT_SHADER: &str = "
    #version 330 core
    out vec4 FragColor;

    uniform vec3 lightColor;

    void main() {
    FragColor = vec4(lightColor, 1.0);
    }
";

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
unsafe fn check_shader_link_success(shader_program: GLuint) {
            let mut success = 0;

            unsafe {
            gl::GetProgramiv(shader_program, gl::LINK_STATUS, &mut success);

            if success == 0 {
                let mut len = 0;
                gl::GetProgramiv(shader_program, gl::INFO_LOG_LENGTH, &mut len);

                let error = CString::from_vec_unchecked(vec![b' '; len as usize]);
                gl::GetProgramInfoLog(
                    shader_program,
                    len,
                    ptr::null_mut(),
                    error.as_ptr() as *mut _
                );

                println!("PROGRAM LINK ERROR:\n{}", error.to_string_lossy());
            }}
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

            check_shader_link_success(shader_program);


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
        println!("ERROR: Uniform '{}' not found", variable);
    } else {
        println!("Uniform variable '{variable}' stored at: {variable_location}");
    }

    variable_location
}
