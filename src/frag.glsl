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
        float spec = pow(max( dot(norm, halfwayDir), 0.0), 4.0);
        vec3 specular =  spec * spec_val * lightColor;

        vec3 lighting = ambient + diffuse + specular;

        vec3 result = lighting*texColor;
        FragColor = vec4(result, 1.0);
    }
