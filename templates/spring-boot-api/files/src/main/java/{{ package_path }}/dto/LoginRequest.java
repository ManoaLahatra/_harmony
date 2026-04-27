{% if use_authentication %}
package {{ package_name }}.dto;

import jakarta.validation.constraints.NotBlank;

public record LoginRequest(
    @NotBlank String username,
    @NotBlank String password
) {
}
{% endif %}
