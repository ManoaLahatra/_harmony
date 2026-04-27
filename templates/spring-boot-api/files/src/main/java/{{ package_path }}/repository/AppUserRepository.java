{% if use_jpa %}
package {{ package_name }}.repository;

import java.util.Optional;

import org.springframework.data.jpa.repository.JpaRepository;

import {{ package_name }}.model.AppUser;

public interface AppUserRepository extends JpaRepository<AppUser, Long> {

    Optional<AppUser> findByUsername(String username);
}
{% endif %}
