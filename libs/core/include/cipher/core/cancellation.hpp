#pragma once

#include <atomic>
#include <memory>

namespace cipher::core {

class CancellationSource;

class CancellationToken {
   public:
    [[nodiscard]] bool cancelled() const noexcept {
        return state_->load(std::memory_order_acquire);
    }

   private:
    explicit CancellationToken(std::shared_ptr<std::atomic_bool> state)
        : state_(std::move(state)) {}
    std::shared_ptr<std::atomic_bool> state_;
    friend class CancellationSource;
};

class CancellationSource {
   public:
    CancellationSource() : state_(std::make_shared<std::atomic_bool>(false)) {}
    [[nodiscard]] CancellationToken token() const noexcept { return CancellationToken{state_}; }
    void cancel() noexcept { state_->store(true, std::memory_order_release); }

   private:
    std::shared_ptr<std::atomic_bool> state_;
};

}  // namespace cipher::core
