#pragma once
#include <condition_variable>
#include <memory>
#include <mutex>
#include <queue>

template<typename T>
class threadsafe_queue
{
    private:
        mutable std::mutex mut;
        std::queue<T> data_queue;
        std::condition_variable data_cond;

    public:
        // Default constructor
        threadsafe_queue();
        void push(T new_value);
        void wait_and_pop(T& value);
        std::shared_ptr<T> wait_and_pop();
        bool try_pop(T& value);
        std::shared_ptr<T> try_pop();
        bool empty() const;
};
