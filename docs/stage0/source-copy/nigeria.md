## What is reflection in Spring Boot?

In the context of Spring Boot, reflection refers to the ability of a program to examine, introspect, and manipulate its own structure at runtime. Reflection allows you to inspect and modify classes, interfaces, methods, fields, annotations, and other program elements dynamically, without needing to know their specific details at compile-time.

Spring Boot leverages reflection extensively to provide various features and functionalities. Here are a few examples of how reflection is used in Spring Boot:

1. Dependency Injection: Spring Boot uses reflection to perform dependency injection, which is a fundamental aspect of the Spring framework. It analyzes the dependencies of a class and injects the appropriate objects or values into those dependencies. Reflection allows Spring Boot to dynamically resolve and instantiate the required dependencies based on their defined annotations or configurations.

2. Component Scanning: Spring Boot relies on component scanning to automatically discover and register beans in the application context. Reflection is used to scan packages and detect classes annotated with Spring stereotypes such as `@Component`, `@Service`, `@Repository`, and `@Controller`. By using reflection, Spring Boot can identify and create instances of these classes as managed beans.

3. Aspect-Oriented Programming (AOP): AOP is a programming paradigm used to separate cross-cutting concerns from the core business logic. Spring Boot uses reflection to apply AOP concepts, such as method interception and advice, by dynamically creating proxies or enhancing classes at runtime.

4. Configuration and Property Binding: Spring Boot allows you to configure your application using properties or YAML files. Reflection is used to analyze and bind these configuration values to specific Java objects or classes. By using reflection, Spring Boot can map properties to their corresponding fields or setter methods, simplifying the configuration process.

5. Annotation Processing: Spring Boot utilizes reflection to process and interpret annotations used within the framework. Annotations provide metadata and instructions that can be accessed and interpreted at runtime using reflection. Spring Boot examines annotations like `@RequestMapping`, `@Autowired`, `@Value`, and many more to determine how to wire dependencies, handle requests, and configure various aspects of the application.

Overall, reflection in Spring Boot enables the framework to dynamically configure, manage dependencies, and provide a flexible programming model that adapts to various runtime conditions and configurations.

---

## What is dependency injection ?
A DI container (or injector) is responsible for managing object creation and supplying dependencies to classes. It typically uses configuration (often in the form of annotations, XML files, or code) to determine which dependencies to inject.

---

## What is spring application context?

In the context of the Spring Framework, the "application context" refers to the central container or core of the Spring Framework that manages the lifecycle of application objects and their dependencies. It is responsible for initializing, configuring, and wiring together the various components of a Spring-based application.

The Spring application context is a container for holding application beans, which are Java objects managed by the Spring Framework. These beans are typically defined and configured using XML files, Java annotations, or Java configuration classes. The application context is responsible for creating these beans, resolving their dependencies, and managing their lifecycle.

The application context provides several key features and functionalities, including:

1. Dependency Injection: The application context performs dependency injection, which is the process of wiring dependencies between different beans. It automatically resolves and injects the dependencies of a bean, reducing the need for explicit object creation and manual wiring.

2. Bean Lifecycle Management: The application context manages the lifecycle of beans, handling their creation, initialization, and destruction. It allows beans to perform certain actions upon initialization or destruction, such as executing custom initialization or cleanup methods.

3. Configuration and Resource Management: The application context handles the configuration of beans, allowing developers to define and manage their properties, relationships, and behavior. It also provides resource management capabilities, such as loading externalized configuration files or accessing resources like databases or message queues.

4. AOP (Aspect-Oriented Programming): The application context supports Aspect-Oriented Programming, which enables the modularization of cross-cutting concerns in an application. It allows developers to separate functionalities like logging, security, or transaction management and apply them across multiple components.

5. Internationalization and Localization: The application context supports internationalization (i18n) and localization (l10n) of application messages and resources. It provides mechanisms for managing different language translations and adapting the application to different locales.

Overall, the Spring application context plays a crucial role in managing the lifecycle and dependencies of beans in a Spring-based application, providing a flexible and powerful framework for building robust and scalable Java applications.

---

## Thread safety

---

## What's Data Type considered Thread safety ?

In computer programming, thread safety refers to the ability of a piece of code or data structure to be accessed and manipulated by multiple threads concurrently without causing any unexpected or incorrect behavior. Some data types are considered thread-safe, meaning they can be safely used in a multi-threaded environment without requiring additional synchronization mechanisms. Here are some commonly used thread-safe data types:

1. Immutable types: Immutable data types, once created, cannot be modified. Since they are read-only, multiple threads can safely access and use them without any synchronization concerns. Examples of immutable types include primitive types (e.g., integers, booleans), strings, and immutable collections like tuples.

2. Atomic types: Atomic types provide atomic operations, which means that their read and write operations are indivisible and thread-safe. They are designed to be used in scenarios where multiple threads need to perform concurrent updates without conflicting with each other. Examples of atomic types include atomic integers, atomic booleans, and atomic references.

3. Synchronized collections: Some programming languages provide synchronized versions of commonly used collections, such as synchronized lists, sets, and maps. These collections internally use synchronization mechanisms to ensure thread safety during concurrent operations. For example, in Java, you can use `Collections.synchronizedList()` to obtain a synchronized list.

4. Concurrent collections: Concurrent collections are specifically designed to be used in multi-threaded scenarios. They provide built-in thread-safe operations and efficient concurrent access. Examples of concurrent collections include `ConcurrentHashMap` and `ConcurrentLinkedQueue` in Java's `java.util.concurrent` package.

5. Locking mechanisms: Various locking mechanisms, such as mutexes, semaphores, and read-write locks, can be used to protect shared data from concurrent modifications. By properly using locks, you can ensure that only one thread can access a critical section of code or data at a time, thus achieving thread safety.

It's important to note that the thread safety of a data type depends on the programming language and the specific implementation. Additionally, even thread-safe data types may require additional synchronization or careful usage in certain scenarios to guarantee correct behavior.

---

## Stateless vs stateful

---

## what is idempotent ? and how can you avoid it 

- disable the button after sending the action 
- create cache mechanism to avoid execute the same query multiple times from the same requester in milliseconds or similar time


---

## when I want to optimize my database, what are the things we should consider it?

- indexing 
- partitioning table 
- query analyzer

--- 

## what is the time complexity before and after creating index on database?

The time complexity of a database operation can vary depending on several factors, including the presence of an index. Let's explore the time complexity before and after creating an index on a database.

Before creating an index:
1. Sequential Search: Without an index, performing a sequential search over a large dataset requires examining each record one by one until a match is found. The time complexity of a sequential search is O(n), where n is the number of records in the database.

2. Sorting: Sorting a large dataset without an index typically requires a comparison-based sorting algorithm like QuickSort or MergeSort, which has an average time complexity of O(n log n).

After creating an index:
Creating an index on a database can significantly improve the performance of certain operations by allowing faster data retrieval. Here's how it affects different types of queries:

1. Index-based Retrieval: When querying for a specific value that is indexed, such as searching for a particular primary key or indexed column value, the time complexity can be reduced to O(log n). This improvement is achieved because the index creates a data structure (e.g., a B-tree) that enables efficient binary searches.

2. Range Queries: If the query involves a range of values, such as selecting all records where a particular column falls within a specified range, the time complexity can be O(log n + k), where k is the number of matching records. The index helps narrow down the search space using the range criteria, and then a logarithmic search is performed within that narrowed range.

3. Join Operations: When joining two or more tables based on indexed columns, the time complexity depends on the join algorithm used (e.g., nested loop, hash join, merge join). However, the presence of indexes can improve the performance of join operations by reducing the number of comparisons required.

It's important to note that creating an index incurs additional overhead during data modification operations (such as inserts, updates, and deletes) because the index needs to be updated as well. Therefore, the decision to create an index should consider the trade-off between improved query performance and the potential impact on data modification operations.


---

## what is the types of indexes in database? 

The time complexity of a database operation can vary depending on several factors, including the presence of an index. Let's explore the time complexity before and after creating an index on a database.

Before creating an index:
1. Sequential Search: Without an index, performing a sequential search over a large dataset requires examining each record one by one until a match is found. The time complexity of a sequential search is O(n), where n is the number of records in the database.

2. Sorting: Sorting a large dataset without an index typically requires a comparison-based sorting algorithm like QuickSort or MergeSort, which has an average time complexity of O(n log n).

After creating an index:
Creating an index on a database can significantly improve the performance of certain operations by allowing faster data retrieval. Here's how it affects different types of queries:

1. Index-based Retrieval: When querying for a specific value that is indexed, such as searching for a particular primary key or indexed column value, the time complexity can be reduced to O(log n). This improvement is achieved because the index creates a data structure (e.g., a B-tree) that enables efficient binary searches.

2. Range Queries: If the query involves a range of values, such as selecting all records where a particular column falls within a specified range, the time complexity can be O(log n + k), where k is the number of matching records. The index helps narrow down the search space using the range criteria, and then a logarithmic search is performed within that narrowed range.

3. Join Operations: When joining two or more tables based on indexed columns, the time complexity depends on the join algorithm used (e.g., nested loop, hash join, merge join). However, the presence of indexes can improve the performance of join operations by reducing the number of comparisons required.

It's important to note that creating an index incurs additional overhead during data modification operations (such as inserts, updates, and deletes) because the index needs to be updated as well. Therefore, the decision to create an index should consider the trade-off between improved query performance and the potential impact on data modification operations.


---

## what is ACID?

---

## System Design for  creating one endpoint that should call third party endpoint and 100 % mobile notification guaranteed for successful transaction 

To design a system that includes calling a third-party endpoint and ensuring 100% guaranteed mobile notifications for successful transactions, you can follow the steps outlined below:

1. **System Architecture:** Set up a server-based system to handle the requests and responses. Use a scalable architecture to handle a large number of requests concurrently.

2. **Endpoint Configuration:** Create an endpoint in your system that will receive the incoming requests from your clients.

3. **Third-Party Integration:** Integrate with the third-party endpoint you need to call. Ensure that you have the necessary API documentation and credentials to communicate with the third party.

4. **Transaction Processing:** When a request is received at your endpoint, process the transaction logic based on your business requirements. This may involve validating the request, performing any necessary computations or operations, and preparing the data to be sent to the third-party endpoint.

5. **Call the Third-Party Endpoint:** Make a request to the third-party endpoint with the prepared data. Handle any errors or exceptions that may occur during the communication.

6. **Transaction Status Tracking:** Implement a mechanism to track the status of the transaction. This can be achieved by assigning a unique identifier to each transaction and storing its details in a database or a message queue.

7. **Notification Service:** Integrate with a reliable mobile notification service provider. This service should have a high success rate in delivering notifications to mobile devices. Popular options include Firebase Cloud Messaging (FCM) for Android devices and Apple Push Notification service (APNs) for iOS devices.

8. **Success Notification:** Once the transaction is successfully processed at the third-party endpoint, store the transaction status as "successful" and trigger a notification to be sent to the user's mobile device. Include relevant details about the transaction in the notification payload.

9. **Retry Mechanism:** Implement a retry mechanism in case the notification fails to be delivered. Set up retry intervals and a maximum number of retries to ensure the notification is eventually sent successfully. You can use techniques like exponential backoff to progressively increase the time between retries.

10. **Error Handling and Monitoring:** Implement error handling and monitoring mechanisms to track any failures or errors that occur during the transaction processing or notification delivery. Set up logging and monitoring tools to receive alerts in case of failures.

11. **Testing and Load Balancing:** Test the system thoroughly to ensure it can handle the expected load. Implement load balancing techniques to distribute the incoming requests across multiple servers, ensuring better performance and availability.

12. **Security Considerations:** Implement proper security measures, such as using encrypted connections (HTTPS) for communication with third-party endpoints and ensuring the secure storage of sensitive data.

By following these steps, you can create a system that includes an endpoint calling a third-party endpoint and guarantees 100% mobile notification delivery for successful transactions. Remember to consider scalability, fault tolerance, and security when designing and implementing your system.