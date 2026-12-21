#include "stack.h"

const char* empty_stack::what() const noexcept
{
    return "empty stack";
}

template<typename T>
threadsafe_stack<T>::threadsafe_stack() {}

template<typename T>
threadsafe_stack<T>::threadsafe_stack(const threadsafe_stack& other)
{
    std::lock_guard<std::mutex> lock(other.m);
    data=other.data;
}

template<typename T>
void threadsafe_stack<T>::push(T new_value)
{
    //std::lock_guard<std::mutex> x = lock(m);
    std::lock_guard<std::mutex> lock(m);
    data.push(std::move(new_value)); // <--- 1
}

template<typename T>
std::shared_ptr<T> threadsafe_stack<T>::pop()
{
    std::lock_guard<std::mutex> lock(m);
    if(data.empty()) throw empty_stack(); // <--- 2
    std::shared_ptr<T> const res(
         std::make_shared<T>(std::move(data.top())) // <--- 3
    );
    data.pop(); // <--- 4
    return res;
}

template<typename T>
void threadsafe_stack<T>::pop(T& value)
{
    std::lock_guard<std::mutex> lock(m);
    if(data.empty()) throw empty_stack();
    value=std::move(data.top()); // <--- 5
    data.pop(); // <--- 6
}

template<typename T>
bool threadsafe_stack<T>::empty() const
{
    std::lock_guard<std::mutex> lock(m);
    return data.empty();
}

// Template definitions live in this .cpp, so the compiler only generates code
// for the types explicitly instantiated here. Add a line for each T you use.
template class threadsafe_stack<int>;
