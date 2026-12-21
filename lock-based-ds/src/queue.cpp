#include "queue.h"
#include <memory>
#include <mutex>

template<typename T>
threadsafe_queue<T>::threadsafe_queue() {};

template<typename T>
void threadsafe_queue<T>::push(T new_value)
{
    std::lock_guard<std::mutex> lk(mut);
    this->data_queue.push(std::move(new_value));
    data_cond.notify_one(); // <--- 1
}

template<typename T>
void threadsafe_queue<T>::wait_and_pop(T& value) // <--- 2
{
    std::unique_lock<std::mutex> lk(mut);
    data_cond.wait(lk, [this] 
                   {
                       return !data_queue.empty();
                   });
    value=std::move(data_queue.front());
    data_queue.pop();
}

template<typename T>
std::shared_ptr<T> threadsafe_queue<T>::wait_and_pop()
{
    std::unique_lock<std::mutex> lk(mut);
    data_cond.wait(lk, [this] 
                   {
                       return !data_queue.empty(); // <--- 4
                   });

    std::shared_ptr<T> res(std::make_shared<T>(std::move(data_queue.front())));
    data_queue.pop();
    return res;
}

template<typename T>
bool threadsafe_queue<T>::try_pop(T& value)
{
    std::lock_guard<std::mutex> lk(mut);
    if (data_queue.empty())
    {
        return false;
    }

    value=std::move(data_queue.front());
    data_queue.pop();
    return true;
}

template<typename T>
std::shared_ptr<T>threadsafe_queue<T>::try_pop()
{
    std::lock_guard<std::mutex> lk(mut);
    if (data_queue.empty())
    {
        return nullptr;
    }

    std::shared_ptr<T> res(std::make_shared<T>(data_queue.front()));
    data_queue.pop();
    return res;
}

template<typename T>
bool threadsafe_queue<T>::empty() const
{
    std::lock_guard<std::mutex> lk(mut);
    return data_queue.empty();
}

// Template definitions live in this .cpp, so the compiler only generates code
// for the types explicitly instantiated here. Add a line for each T you use.
template class threadsafe_queue<int>;
