#pragma once
#include <exception>
#include <memory>
#include <mutex>
#include <stack>


/*
    This is essentially 'serialization' of threads since the lock 
    prevents other threads from ever being able to interact with the stack
    in any way.

    "This serialization of threads can potentially limit the performance
    of an application where there’s significant contention on the stack: while a thread is
    waiting for the lock, it isn’t doing any useful work. Also, the stack doesn’t provide any
    means of waiting for an item to be added, so if a thread needs to wait, it must periodi-
    cally call empty(), or call pop() and catch the empty_stack exceptions. This makes
    this stack implementation a poor choice if such a scenario is required, because a wait-
    ing thread must either consume precious resources checking for data or the user
    must write external wait and notification code (for example, using condition vari-
    ables), which might render the internal locking unnecessary and therefore wasteful."
*/

struct empty_stack: std::exception
{
    const char* what() const noexcept override;
};

template<typename T>
class threadsafe_stack
{
    private:
        std::stack<T> data;
        mutable std::mutex m;

    public:
        threadsafe_stack(){}
        threadsafe_stack(const threadsafe_stack& other)
        {
            std::lock_guard<std::mutex> lock(other.m);
            data=other.data;
        }

        threadsafe_stack& operator=(const threadsafe_stack&) = delete;
        
        void push(T new_value)
        {
            //std::lock_guard<std::mutex> x = lock(m);
            std::lock_guard<std::mutex> lock(m);
            data.push(std::move(new_value)); // <--- 1
        }

        std::shared_ptr<T> pop()
        {
            std::lock_guard<std::mutex> lock(m);
            if(data.empty()) throw empty_stack(); // <--- 2
            std::shared_ptr<T> const res(
                 std::make_shared<T>(std::move(data.top())) // <--- 3
            );
            data.pop(); // <--- 4
            return res;
        }

        void pop(T& value)
        {
            std::lock_guard<std::mutex> lock(m);
            if(data.empty()) throw empty_stack();
            value=std::move(data.top()); // <--- 5
            data.pop(); // <--- 6
        }

        bool empty() const
        {
            std::lock_guard<std::mutex> lock(m);
            return data.empty();
        }
};

