## what is the difference between monolithic architecture and microservices architecture ?

---------------------------------------------------

## Pros of monolithic architecture over microservices architecture ?

---------------------------------------------------

## What are the design patterns for microservices architecture ?

- API gateway: An API gateway is a single point of entry for all requests to the microservices in an application. This can help to improve security and performance by routing requests to the appropriate microservices.

- Circuit breaker: A circuit breaker is a pattern that can help to prevent cascading failures in microservices architectures. When a microservice fails, the circuit breaker will stop sending requests to it until it recovers. This can help to protect the rest of the application from being brought down by a single failure.


- Service registry: A service registry is a central repository that stores information about all of the microservices in an application. This can help to make it easier for microservices to find each other and communicate with each other.

- Event sourcing: Event sourcing is a pattern that stores the history of an event in a microservice as a series of events. This can be helpful for debugging and auditing microservices. so instead of direct calls microsorvices each other we can use kafka or any other queue 

- Database per microservice: This pattern assigns each microservice its own database. This can help to improve the scalability and performance of microservices by isolating them from each other.

- Saga pattern: This pattern helps to coordinate the interactions between multiple microservices.

---------------------------------------------------

## Do you know design Patterns ?

Design patterns are reusable solutions to commonly occurring problems in software design. They are considered best practices that help developers create more maintainable, scalable, and efficient code. Design patterns are language-agnostic and can be applied in various programming paradigms. There are several types of design patterns, classified into three main categories:

1. Creational Patterns:
   - Factory Method: Provides an interface for creating objects but allows subclasses to decide which class to instantiate.
   - Abstract Factory: Provides an interface for creating families of related or dependent objects without specifying their concrete classes.
   - Singleton: Ensures a class has only one instance and provides a global access point to that instance.
   - Builder: Separates the construction of a complex object from its representation, allowing the same construction process to create different representations.
   - Prototype: Creates new objects by copying existing ones, avoiding the overhead of creating objects from scratch.

2. Structural Patterns:
   - Adapter: Converts the interface of a class into another interface clients expect, making incompatible classes work together.
   - Bridge: Decouples an abstraction from its implementation, allowing them to vary independently.
   - Composite: Represents hierarchical relationships of objects in a tree-like structure, allowing clients to treat individual objects and compositions of objects uniformly.
   - Decorator: Dynamically adds responsibilities to objects, providing a flexible alternative to subclassing for extending functionality.
   - Facade: Provides a simplified interface to a complex subsystem, making it easier to use for clients.

3. Behavioral Patterns:
   - Observer: Defines a one-to-many dependency between objects, so when one object changes state, all its dependents are notified automatically.
   - Strategy: Defines a family of algorithms, encapsulates each one, and makes them interchangeable, allowing clients to choose algorithms without modifying their code.
   - Template Method: Defines the skeleton of an algorithm in a method, allowing subclasses to override specific steps of the algorithm without changing its structure.
   - Command: Encapsulates a request as an object, allowing parameterization of clients with different requests and queuing of requests.
   - State: Allows an object to change its behavior when its internal state changes, appearing as if it changed its class.

These patterns provide a common vocabulary for developers to discuss software design concepts, improve communication, and promote better code organization. When applying design patterns, it's essential to understand the problem context and choose the appropriate pattern for the situation at hand.
---------------------------------------------------

## Explain One of design Patterns?

---------------------------------------------------

## Explain OOP principles?

---------------------------------------------------

## If you have an interface B and Class A also you need to implement them into class C?

- most probably he was talk about dependency inversion 

---------------------------------------------------

## What is Polymorphism?

---------------------------------------------------

## Override vs overload

---------------------------------------------------

## if you have a class `A` extends a class `B` how can you access the method in class `B` ?
- `super.methodName`

---------------------------------------------------

## What are SOLID principle? and explain them

---------------------------------------------------

## Different types of data structure ?

---------------------------------------------------

## your driving a car and there a lot of cars in front of you and behind of you, it's only one line and you go into a tunnel and you can come from the other side of the tunnel the same way, can you think of data structure that this situation represent ?

- Dequeue

---------------------------------------------------

## FIFO vs LIFO and What is data structure for LIFO?

---------------------------------------------------

## Array list vs Linked list ? and which one is better to add element in the middle of it.

- So to add an element in the middle, LinkedList is better as it takes constant time O(1) compared to O(n) for ArrayList.

---------------------------------------------------

## we have a linked list which is implementing list and what other interfaces in java, linked list is implementing queue or dequeue
In Java, a LinkedList implements the List interface, as you mentioned. Additionally, LinkedList also implements the Deque interface, which stands for "double-ended queue." This means that a LinkedList can be used as both a queue and a deque (pronounced "deck").


---------------------------------------------------

## Hash Map explain how it's working?
A `HashMap` is a data structure in Java that implements the `Map` interface. It provides an efficient way to store and retrieve key-value pairs. It uses a technique called hashing to store and retrieve elements in near-constant time.

Here's how a `HashMap` works:

1. Hashing Function: When you insert a key-value pair into a `HashMap`, the hashing function is applied to the key. The hashing function converts the key into an integer value called the hash code. The hash code is used to determine the index where the key-value pair will be stored in an internal array.

2. Index Calculation: The hash code is then used to calculate the index in the internal array where the key-value pair will be stored. The index is calculated by applying a hash function to the hash code. The hash function typically involves taking the modulo (%) of the hash code with the size of the internal array to ensure the index falls within the valid range.

3. Collision Handling: Since different keys can result in the same hash code or the same index, collisions can occur. Collisions happen when multiple keys map to the same index in the internal array. To handle collisions, `HashMap` uses a technique called chaining. Each index in the internal array can store a linked list or a binary tree (starting from Java 8) of key-value pairs. If a collision occurs, the new key-value pair is added to the linked list or binary tree at the corresponding index.

4. Retrieval: When you want to retrieve a value associated with a key from the `HashMap`, the same hash function is applied to the key to calculate the index. The `HashMap` then traverses the linked list or binary tree at that index to find the matching key and return its associated value. This retrieval process is fast since it only needs to iterate over a small number of elements at the same index.

5. Capacity and Load Factor: `HashMap` has an initial capacity that determines the size of the internal array. It also has a load factor, which is a threshold that determines when the internal array should be resized to maintain performance. When the number of key-value pairs in the `HashMap` exceeds the load factor multiplied by the current capacity, the internal array is resized and all the key-value pairs are rehashed to distribute them evenly across the new array.

By using a hashing function and handling collisions efficiently, `HashMap` provides a fast and efficient way to store and retrieve key-value pairs. It is widely used in Java for its flexibility and performance characteristics.

---------------------------------------------------

## what is a string in Java? and why it's immutable ?

---------------------------------------------------

## explain String Pool, what is the other kinds of pool?

In Java, the string pool is a special area of memory where string literals are stored. When you create a string using the double quotes notation, such as `"Hello"`, Java automatically checks the string pool to see if an identical string already exists. If it does, the existing string is returned instead of creating a new one. This mechanism is known as string interning.

The string pool offers several benefits, including:

1. Memory Efficiency: Since string literals are shared and reused, it reduces memory consumption. Instead of having multiple instances of the same string, only one instance is stored in the pool.

2. Performance Optimization: Comparing strings for equality becomes faster and more efficient since string literals with the same content refer to the same object in the pool.

Besides the string pool, there are other types of pools in Java:

1. Integer Pool: Java maintains an Integer pool for a range of integers (-128 to 127 by default). When you create an `Integer` object using the `Integer.valueOf(int)` method within this range, it checks the pool first. If the integer value is within the pool range, the corresponding `Integer` object is returned from the pool instead of creating a new one. This pool helps conserve memory and improve performance for commonly used integer values.

2. Connection Pool: In database programming, a connection pool is used to manage a set of pre-initialized database connections. Instead of creating a new connection every time it is needed, a connection pool provides a set of reusable connections, reducing the overhead of creating new connections for each database operation.

3. Object Pool: An object pool is a collection of pre-initialized objects that can be borrowed, used, and returned to the pool when no longer needed. Object pooling is useful when creating and destroying objects is expensive, and reusing existing objects can improve performance.

It's important to note that while the string pool and integer pool are managed internally by the Java runtime, other types of pools like connection pools and object pools are typically implemented using specialized libraries or frameworks.

---------------------------------------------------

## How the memory model is working ?

The memory model in Java specifies how the Java virtual machine manages memory and how the garbage collector works. Here are some key aspects:

- Heap memory - This is where objects and arrays are allocated. The heap size can be configured with JVM options.

- Stack memory - This is where local variables, method invocations and references are stored. Each thread has its own stack.

- Memory allocation - Objects are allocated on the heap using the new keyword. Primitive types like int, boolean etc are allocated on stack.

- Garbage collection - The heap is managed via garbage collection to free up unused memory. Objects no longer referenced are eligible for GC.

- Young Generation - This is part of the heap optimized for allocating new objects. Short-lived objects are allocated and deleted here.

- Old Generation - Longer lived objects are eventually moved here after surviving young generation GC cycles.

- Permanent Generation - This stores metadata like classes, methods, const strings etc.

- Generational GC - The young generation is GC'ed more frequently than the old generation.

- GC tuning - GC can be tuned via options like -Xmx for max heap size, -Xms for initial heap size etc.

So in summary, the memory model defines how memory is allocated, managed and collected in Java through various generations in the heap and a generational garbage collection strategy.

---------------------------------------------------

## reference by type vs reference by value?

In Java, variables can be passed by value or by reference depending on whether a primitive type or object is used.

Passing by value means passing a copy of the variable's value. Passing by reference means passing the address so that the same variable can be accessed.

For primitive types like int, float, boolean etc:

- Java is pass by value. The value of the primitive is copied.

For example:

```java
int x = 5;
int y = x; //copies value of x into y
```

For object references like String, arrays, user defined objects: 

- Java is pass by reference. The reference/address of the object is copied. 

For example:

```java
String text = "Hello"; 
String text2 = text; //text and text2 point to same object
```

So in summary:

- Primitive types are pass by value in Java. 
- Object references are pass by reference in Java.

This is an important distinction in how variables are passed and accessed in Java methods.
---------------------------------------------------

## primitive will store in the stack, however the object will be stored in the heap and the reference of it will be stored in the stack, when you remove the object from stack the garbage collection will take care of it's value in the heap

---------------------------------------------------

## is it possible to call garbage collection in Java? Is this a good practice ?
Yes, it is possible to call the garbage collector in Java using the `System.gc()` method. This method is a hint to the Java Virtual Machine (JVM) that it would be a good time to run the garbage collector, but it doesn't guarantee that the garbage collector will actually run.

So you will never know when JVM will decide to trigger it, cause it's just a hint.

---------------------------------------------------

## what kind of database you know?

---------------------------------------------------

## what is the difference between oracle and mongo database

Here are some key differences between Oracle and MongoDB databases:

- Oracle is a relational database while MongoDB is a document-oriented NoSQL database. 

- Oracle uses SQL syntax while MongoDB uses JSON-like documents with BSON syntax.

- Oracle has a predefined schema while MongoDB has a dynamic schema.

- Oracle tables consist of rows and columns while MongoDB stores documents made up of key-value pairs.

- Oracle supports complex joins while MongoDB does not support joins. MongoDB uses embedded documents to related data.

- Oracle is better for complex transactions while MongoDB has limited transaction support.

- Oracle provides ACID compliance whereas MongoDB provides limited ACID transaction compliance.

- Oracle has advanced security features while MongoDB has basic built-in security.

- Oracle runs on a single server while MongoDB can run as a clustered database on multiple servers.

- Oracle is vertically scalable while MongoDB is horizontally scalable.

- Oracle has a greater learning curve while MongoDB is easier to get started with.

In summary, Oracle is an RDBMS good for highly structured data while MongoDB is a document store well-suited for unstructured data and modern applications needing flexibility.

---------------------------------------------------
## Oracle is vertically scalable while MongoDB is horizontally scalable

The difference between vertical and horizontal scalability is an important concept when comparing databases like Oracle and MongoDB.

Vertical Scalability refers to increasing the resources (CPU, RAM, Storage, etc) on a single server or database instance. 

For example, upgrading from a small Oracle server to a larger, more powerful server to get better performance.

Horizontal Scalability means distributing the load across multiple commodity servers or a cluster of databases.

For example, in MongoDB, adding more shard servers to scale out a database cluster to handle increased load and data.

Key differences:

- Vertical scaling has hardware limits on a single server. Horizontal scaling is more flexible using commodity servers.

- Vertical scaling usually requires downtime/migrations. Horizontal scaling is continuous, just add more nodes.

- Vertical scaling has higher costs as you need more powerful hardware. Horizontal scaling uses cheaper commodity servers.

So in summary:

- Oracle leverages vertical scaling by relying on a single powerful server.

- MongoDB leverages horizontal scaling across a cluster of database servers.

This impacts how they can scale to support larger data loads and workloads.

---------------------------------------------------

## What is the relational database?

A relational database is a type of database that stores data in relations (tables). The key aspects of a relational database are:

- Organizes data into one or more tables (or relations) of columns and rows. 

- Each table has a unique primary key column used to identify rows.

- Tables can be related to each other via foreign keys that reference primary keys in other tables.

- Uses SQL (Structured Query Language) to perform operations: queries, inserts, updates, deletes.

- Schema defines the structure of the database - tables, columns, data types, constraints, etc.

- ACID properties (Atomicity, Consistency, Isolation, Durability) ensure data integrity.

- Normalization rules are applied to avoid data redundancy and anomalies.

- Support complex join operations to connect data from multiple tables.

Some popular relational databases are Oracle, MySQL, Microsoft SQL Server, PostgreSQL. They provide safe, robust data storage and retrieval for applications. The rigid schema and relations enable reliability and control over data. But relational databases can be less flexible than NoSQL databases.

In summary, a relational database is a powerful yet structured way to organize, store, manipulate and query data for applications efficiently. The relational model using tables, keys and SQL is a major paradigm in database management systems.

---------------------------------------------------

## What kind of joins in SQL database?

## What are the right join 

---------------------------------------------------

## And how can get count of the specific column values?
- using aggregation (group by)

---------------------------------------------------

## What kind of relation between tables ?
Here are examples of the different types of relationships between tables:

1. One-to-One (1:1):
   - Example: "Person" table and "Passport" table. Each person can have only one passport, and each passport is associated with only one person.

2. Many-to-One (M:1):
   - Example: "City" table and "Country" table. Many cities can belong to a single country, but each city is associated with only one country.

3. One-to-Many (1:M):
   - Example: "Department" table and "Employee" table. A department can have many employees, but each employee is associated with only one department.

4. Many-to-Many (M:M):
   - Example: "Student" table and "Course" table. A student can enroll in multiple courses, and each course can have multiple students. To represent this relationship, an intermediary table called a "junction" or "pivot" table is used, which contains the primary keys of both the "Student" and "Course" tables.

It's important to note that these are just examples, and the actual relationships between tables depend on the specific data model and requirements of the system being designed.

---------------------------------------------------

## What is ACID?

ACID is an acronym for Atomicity, Consistency, Isolation, and Durability. It represents a set of properties that ensure reliable and secure transaction processing in a database system. Here are short explanations and examples for each component:

1. Atomicity: All or nothing. Either all operations of a transaction are completed successfully, or none of them take effect. For example, when transferring money from one bank account to another, if the debit from one account succeeds but the credit to the other fails, the entire transaction is rolled back.

2. Consistency: Ensures that a transaction brings the database from one valid state to another. For instance, when inserting a new record into a database, all the required fields must be filled correctly to maintain consistency. If any of the fields violate the defined constraints, the transaction is aborted.

3. Isolation: Transactions occur independently without interference from other concurrent transactions. This prevents data inconsistency caused by concurrent updates. For example, if two users simultaneously attempt to update the same record in a database, isolation ensures that one user's changes are not visible to the other until the transaction is complete.

4. Durability: Guarantees that once a transaction is committed, its changes are permanent and will survive any system failures. For instance, if a power outage occurs immediately after a transaction is committed, the database will ensure that the changes made by the transaction are still intact when the system restarts.

These ACID properties collectively provide reliability, data integrity, and fault tolerance in database systems, ensuring that transactions are processed accurately and consistently.

---------------------------------------------------

## have you used multithreading in java ?

In Java, there are several ways to implement multithreading. Here are some common approaches:

1. Extending the Thread class:
   ```java
   class MyThread extends Thread {
       public void run() {
           // Thread logic goes here
       }
   }
   
   // Create and start the thread
   MyThread thread = new MyThread();
   thread.start();
   ```

2. Implementing the Runnable interface:
   ```java
   class MyRunnable implements Runnable {
       public void run() {
           // Thread logic goes here
       }
   }
   
   // Create a thread and pass the runnable object to it
   Thread thread = new Thread(new MyRunnable());
   thread.start();
   ```

3. Using lambda expressions (Java 8+):
   ```java
   Thread thread = new Thread(() -> {
       // Thread logic goes here
   });
   thread.start();
   ```

4. Using the Executor framework:
   ```java
   ExecutorService executor = Executors.newFixedThreadPool(5); // Create a thread pool
   
   // Submit tasks to the thread pool
   executor.submit(() -> {
       // Thread logic goes here
   });
   
   // Shutdown the executor when you're done with it
   executor.shutdown();
   ```

5. Using the Callable interface and Future objects:
   ```java
   ExecutorService executor = Executors.newFixedThreadPool(5); // Create a thread pool
   
   // Submit a task and obtain a Future object
   Future<Integer> future = executor.submit(() -> {
       // Thread logic goes here
       return 42;
   });
   
   // Perform other operations
   
   // Retrieve the result from the Future object
   Integer result = future.get();
   
   // Shutdown the executor when you're done with it
   executor.shutdown();
   ```

These are some of the common ways to implement multithreading in Java. Choose the approach that suits your requirements and programming style.

---------------------------------------------------

## What a dead lock in java and how do you overcome of it?

A deadlock in Java refers to a situation where two or more threads are blocked forever, waiting for each other. Some key points about deadlocks:

- Deadlock occurs when thread 1 locks resource A and waits for resource B, while thread 2 locks resource B and waits for resource A.

- Neither thread can proceed as they wait for the other resource to be released. This results in a deadlock.

- Deadlocks can occur in synchronized blocks when inconsistent locking order is used.

Some ways to avoid deadlocks in Java:

- Avoid nested synchronized blocks and locks.

- Use consistent lock ordering - all threads should obtain locks in the same global order.

- Use Thread.yield() to force context switches if deadlock suspected.

- Use Lock objects with tryLock() instead of synchronized blocks.

- Set timeouts on locks/semaphores.

- Avoid blocking calls in synchronized code.

- Use Deadlock Detection tools to detect and resolve deadlocks programmatically. 

- Handle InterruptedException on wait() calls in threads properly.

So in summary, deadlocks can freeze application execution. By understanding conditions that lead to deadlocks and techniques to avoid them, we can write cleaner concurrent Java code.

---------------------------------------------------

## Do you know what starvation is in multithreading?
- lower priority threads may gets in starvation if there is a lot of higher priority threads

-----
## in java extends Thread vs implements Runnable ? 

In Java, you can create threads by either extending the `Thread` class or implementing the `Runnable` interface. Both approaches allow you to define the code that will run in the thread. However, there are some differences between these two approaches:

1. Extending `Thread` class:
   - When you extend the `Thread` class, you create a new class that is a thread itself.
   - This approach is suitable when your custom thread requires overriding some specific methods of the `Thread` class, such as `run()` method, to define the thread's behavior.
   - However, Java does not support multiple inheritance, so if you extend the `Thread` class, your class cannot extend any other class.

Example of extending `Thread` class:

```java
public class MyThread extends Thread {
    @Override
    public void run() {
        // Thread's behavior goes here
    }
}

// Creating and starting the thread
MyThread myThread = new MyThread();
myThread.start();
```

2. Implementing `Runnable` interface:
   - When you implement the `Runnable` interface, you create a separate class that represents the task to be executed by a thread.
   - This approach is more flexible because you can still extend another class in your custom class while implementing `Runnable`, allowing you to separate the thread's behavior from the class's inheritance hierarchy.
   - By using `Runnable`, you can also achieve better code reusability because multiple threads can share the same instance of the `Runnable` implementation.

Example of implementing `Runnable` interface:

```java
public class MyRunnable implements Runnable {
    @Override
    public void run() {
        // Thread's behavior goes here
    }
}

// Creating the thread and passing the Runnable instance
Thread myThread = new Thread(new MyRunnable());
myThread.start();
```

In general, it is often recommended to prefer implementing `Runnable` over extending `Thread` to promote better code organization and reusability. However, there might be some cases where extending `Thread` could be useful, particularly when you need to override specific thread-related methods.

---------------------------------------------------

## What is the content types of rest end points ?
- text/html
- application/xml
- application/json

---------------------------------------------------

## List HTTP Methods ?

HTTP (Hypertext Transfer Protocol) defines several methods (also known as verbs) that indicate the desired action to be performed on the target resource. These methods are used in the request part of the HTTP message. The most common HTTP methods are:

1. GET: Requests data from a specified resource. It should not have any side effects on the server (i.e., it should be idempotent).

2. POST: Submits data to be processed to a specified resource, often resulting in the creation of a new resource on the server. It may have side effects on the server (i.e., it is not idempotent).

3. PUT: Updates or replaces a specified resource with new data. It is idempotent, meaning that multiple identical requests will have the same result as a single request.

4. DELETE: Deletes the specified resource from the server.

5. PATCH: Applies partial modifications to a resource. It is used to apply changes to an existing resource without replacing the entire resource.

6. HEAD: Asks for the response headers of the specified resource without getting the resource itself. It is often used to check if a resource has changed since the last request.

7. OPTIONS: Retrieves the HTTP methods that are supported by the specified resource. It is useful for determining the available methods on a given resource.

8. TRACE: Echoes back the received request to the client, allowing the client to see what headers and content were received.

9. CONNECT: Used to establish a network connection with a resource, typically for use with SSL (Secure Socket Layer) tunneling.

Note that some of these methods have specific use cases and may not be supported or allowed by all servers or applications. Additionally, some methods are more commonly used in specific scenarios, like GET and POST being the most widely used methods for standard web applications.

---------------------------------------------------

## What is the difference between put and patch?
In the context of web services and APIs, "PUT," "PATCH," and "POST" are HTTP methods used to perform different operations on resources. Here's a breakdown of their differences:

1. POST (Create):
   - The POST method is used to create a new resource on the server.
   - Each time a POST request is made, a new resource is created with a unique identifier assigned by the server.
   - It is non-idempotent, meaning multiple identical POST requests can create multiple resources with different identifiers.
   - Typically, the request body contains the data that will be used to create the new resource.

2. PUT (Update/Replace):
   - The PUT method is used to update or replace an existing resource on the server.
   - When sending a PUT request, the entire representation of the resource is replaced with the new representation provided in the request.
   - It is idempotent, meaning multiple identical PUT requests will have the same result.
   - The request body contains the complete updated representation of the resource.

3. PATCH (Update/Modify):
   - The PATCH method is used to make partial modifications to an existing resource.
   - Unlike PUT, PATCH only requires sending the changes or updates that need to be applied to the resource, rather than the entire representation.
   - It is not necessarily idempotent, as multiple identical PATCH requests may result in different outcomes.
   - The request body contains instructions on how the resource should be modified.

In summary, POST is used to create new resources, PUT is used to update or replace an entire resource, and PATCH is used to make partial modifications to an existing resource. The choice between these methods depends on the specific requirements and semantics of the API you are working with.

---------------------------------------------------

## Http Status Codes?
HTTP status codes are three-digit numbers returned by servers in response to a client's request made through the HTTP protocol. These codes indicate the status of the requested resource or the success/failure of the request. HTTP status codes are grouped into five classes, each represented by the first digit of the code:

1xx (Informational): The request was received, and the server is continuing to process it.

2xx (Successful): The request was successfully received, understood, and accepted.

3xx (Redirection): The client must take additional action to complete the request.

4xx (Client Error): The request contains bad syntax or cannot be fulfilled by the server.

5xx (Server Error): The server failed to fulfill a valid request.

Here are some of the commonly encountered HTTP status codes:

- 200 OK: The request was successful, and the server has returned the requested data.
- 201 Created: The request was successful, and a new resource was created as a result.
- 204 No Content: The request was successful, but there is no data to send in the response.
- 301 Moved Permanently: The requested resource has been permanently moved to a different URL.
- 302 Found (or 307 Temporary Redirect): The requested resource is temporarily located at a different URL.
- 400 Bad Request: The server could not understand the request due to client error or malformed request syntax.
- 401 Unauthorized: The request requires user authentication. The client must provide valid credentials.
- 403 Forbidden: The server understood the request, but the client does not have permission to access the requested resource.
- 404 Not Found: The requested resource could not be found on the server.
- 500 Internal Server Error: The server encountered an unexpected condition that prevented it from fulfilling the request.
- 503 Service Unavailable: The server is not ready to handle the request. Commonly used during maintenance or when the server is overloaded.

These are just a few examples of HTTP status codes. There are many more, each representing a specific condition or response from the server. Whenever you make an HTTP request, you'll typically receive one of these status codes in the response header, helping you understand the outcome of your request.

---------------------------------------------------

## what are the essential components in spring boot?

1. Spring Core (dependency injection, inversion of control, AOP)
2. Auto-Configuration
3. Embedded Server
4. Spring Boot Starters
5. Actuator (monitoring and management)
6. Spring Boot CLI
7. Spring Data (data access)
8. Spring Security (authentication and authorization)

---------------------------------------------------

## What kind of dependency injection introduced in spring boot?

---------------------------------------------------

## @RequestMapping vs @GetMapping

---------------------------------------------------

## What are you using for unit testing?
Sure, here are some examples of how to use the testing frameworks and libraries mentioned earlier in Java Spring Boot applications:

1. **JUnit**:

```java
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.assertEquals;

class CalculatorTest {
    private Calculator calculator = new Calculator();

    @Test
    void testAdd() {
        int result = calculator.add(2, 3);
        assertEquals(5, result);
    }
}
```

2. **Mockito**:

```java
import org.junit.jupiter.api.Test;
import org.mockito.Mockito;

class UserServiceTest {
    @Test
    void testGetUserName() {
        UserRepository mockRepo = Mockito.mock(UserRepository.class);
        Mockito.when(mockRepo.findById(1)).thenReturn(new User(1, "John"));

        UserService userService = new UserService(mockRepo);
        String userName = userService.getUserName(1);

        assertEquals("John", userName);
    }
}
```

3. **Spring Test**:

```java
import org.junit.jupiter.api.Test;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.context.SpringBootTest;
import org.springframework.boot.test.mock.mockito.MockBean;

@SpringBootTest
class UserServiceIntegrationTest {
    @Autowired
    private UserService userService;

    @MockBean
    private UserRepository userRepository;

    @Test
    void testGetUserName() {
        User user = new User(1, "John");
        Mockito.when(userRepository.findById(1)).thenReturn(user);

        String userName = userService.getUserName(1);
        assertEquals("John", userName);
    }
}
```

4. **AssertJ**:

```java
import org.junit.jupiter.api.Test;
import static org.assertj.core.api.Assertions.assertThat;

class StringUtilsTest {
    @Test
    void testTruncateString() {
        String result = StringUtils.truncateString("Hello, World!", 5);
        assertThat(result).isEqualTo("Hello");
    }
}
```

5. **MockMVC**:

```java
import org.junit.jupiter.api.Test;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.autoconfigure.web.servlet.WebMvcTest;
import org.springframework.test.web.servlet.MockMvc;
import org.springframework.test.web.servlet.request.MockMvcRequestBuilders;
import org.springframework.test.web.servlet.result.MockMvcResultMatchers;

@WebMvcTest(UserController.class)
class UserControllerTest {
    @Autowired
    private MockMvc mockMvc;

    @Test
    void testGetUser() throws Exception {
        mockMvc.perform(MockMvcRequestBuilders.get("/users/1"))
               .andExpect(MockMvcResultMatchers.status().isOk())
               .andExpect(MockMvcResultMatchers.jsonPath("$.name").value("John"));
    }
}
```

6. **TestContainers**:

```java
import org.junit.jupiter.api.Test;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.context.SpringBootTest;
import org.testcontainers.junit.jupiter.Container;
import org.testcontainers.junit.jupiter.Testcontainers;

@SpringBootTest
@Testcontainers
class UserRepositoryIntegrationTest {
    @Container
    private static final PostgreSQLContainer<?> postgres = new PostgreSQLContainer<>("postgres:13");

    @Autowired
    private UserRepository userRepository;

    @Test
    void testSaveUser() {
        User user = new User("John");
        User savedUser = userRepository.save(user);
        assertThat(savedUser.getId()).isNotNull();
    }
}
```

7. **WireMock**:

```java
import org.junit.jupiter.api.Test;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.context.SpringBootTest;
import com.github.tomakehurst.wiremock.WireMockServer;
import static com.github.tomakehurst.wiremock.client.WireMock.*;

@SpringBootTest
class ExternalServiceClientTest {
    @Autowired
    private ExternalServiceClient client;

    private WireMockServer wireMockServer = new WireMockServer(8089);

    @Test
    void testGetData() {
        wireMockServer.start();
        configureFor("localhost", 8089);
        stubFor(get(urlEqualTo("/api/data"))
                .willReturn(aResponse()
                        .withStatus(200)
                        .withBody("{\"value\":42}")));

        String data = client.getData();
        assertThat(data).isEqualTo("{\"value\":42}");
        wireMockServer.stop();
    }
}
```

8. **Awaitility**:

```java
import org.awaitility.Awaitility;
import org.junit.jupiter.api.Test;

import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicInteger;

class AsyncServiceTest {
    @Test
    void testAsyncIncrement() {
        AtomicInteger counter = new AtomicInteger(0);
        Executors.newSingleThreadExecutor().execute(() -> {
            counter.incrementAndGet();
        });

        Awaitility.await().atMost(Duration.ofSeconds(5))
                  .untilAtomic(counter, Matchers.equalTo(1));
    }
}
```

These examples demonstrate how to use various testing frameworks and libraries to write unit tests, integration tests, and mock external dependencies in Java Spring Boot applications. The choice of which tools to use often depends on the specific testing requirements and the team's preferences.
---------------------------------------------------

## What is Test Driven Development?

---------------------------------------------------

## Palindrome

```java
 public static boolean isPalindrome(String word) {
        int left = 0;
        int right = word.length() - 1;

        while (left < right) {
            if (word.charAt(left) != word.charAt(right)) {
                return false;
            }
            left++;
            right--;
        }

        return true;
    }

```