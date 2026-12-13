#include <cipher/security/secret.hpp>

#include <algorithm>

namespace cipher::security {

SecretString::~SecretString() {
    std::fill(value_.begin(), value_.end(), '\0');
}

}  // namespace cipher::security
