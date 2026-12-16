---------- Workfall 
## leet code
Given an input string, write a function that returns the run length encoding string for input string.
For example, if the input string is "wwwwaaadexxxxx".

Ex: -Run Length Encoding of "aaabbbbbcccc" is "a3b5c4"

------------------------------------------------

## What are object orinted concepts in Java?

1- inheritance
2- plymorphism (overid, overload) 
3- encapsolation (hiding complixity)
4- abstraction (have default function implentation)

----------------------------------------------------

## What is immutable class in java?

-----------------------------------------------------

## What is the benefits of immutable class?

Immutable classes in Java offer several benefits:

1. Thread safety: Immutable objects are inherently thread-safe because their state cannot be changed. Multiple threads can safely access and share immutable objects without the need for synchronization mechanisms.

2. Simplicity and predictability: Immutable classes have a simple and predictable behavior since their state remains constant after creation. This makes them easier to reason about and reduces the chances of bugs caused by unexpected state changes.

3. Caching and performance: Immutable objects can be safely cached since their state cannot be modified. This can lead to performance improvements by avoiding redundant object creation and reducing memory usage.

4. Sharing and reuse: Immutable objects can be safely shared across different parts of a program without worrying about unintended modifications. They are ideal for keys in hash maps or elements in sets, as their immutability ensures consistent hashing and equality checks.

5. Security: Immutable classes contribute to the security of an application by preventing unauthorized modifications to sensitive data. This is particularly relevant when dealing with cryptographic operations or user authentication.

6. Easy hash code and equality implementation: Immutable objects have a straightforward implementation of `hashCode()` and `equals()` methods, as they depend only on the object's state at creation. This simplifies the process of implementing value-based equality semantics.

Overall, immutable classes promote code correctness, enhance concurrency, and improve performance by reducing the complexity associated with mutable state. They are particularly useful when dealing with multi-threaded environments, caching scenarios, and functional programming paradigms.


-------------------------------------------------
## What are data structures you are familiar with in java?

Here are some commonly used data structures in Java:

1. Arrays
2. ArrayList
3. LinkedList
4. Stack
5. Queue
6. PriorityQueue
7. HashSet
8. TreeSet
9. HashMap
10. TreeMap
11. Graph
12. Hashtable

These data structures provide various ways to store and organize data in Java programs.

----------------------------------------------------------------------------

## List VS ArrayList?

----------------------------------------------------------------------------

## List VS LinkedList? and which one is faster in insert in a specific index?

LinkedList is a specific implementation of the List interface that uses a doubly-linked list data structure.

----------------------------------------------------------------------------

## Set VS List?

----------------------------------------------------------------------------

## Imagine you have a List of Objects (name,age,etc...) How will you do Sort by age ?

-------------------------------------------------------------

## Comparable VS Comparator in java ? 

In Java, both `Comparable` and `Comparator` are interfaces used for comparing objects, but they serve different purposes:

1. **Comparable:** The `Comparable` interface is used to define the natural ordering of objects. It allows a class to implement a method called `compareTo()`, which determines how instances of that class should be ordered. The `compareTo()` method returns a `negative integer, zero, or a positive` integer to indicate whether the current object is less than, equal to, or greater than the object being compared, respectively. By implementing the `Comparable` interface, objects of that class can be sorted and ordered using methods like `Collections.sort()` or `Arrays.sort()`.

Here's an example of using `Comparable`:

```java
import java.util.ArrayList;
import java.util.Collections;

public class Example implements Comparable<Example> {
    private int value;

    public Example(int value) {
        this.value = value;
    }

    public int getValue() {
        return value;
    }

    @Override
    public int compareTo(Example other) {
        return Integer.compare(this.value, other.value);
    }

    public static void main(String[] args) {
        ArrayList<Example> list = new ArrayList<>();
        list.add(new Example(3));
        list.add(new Example(1));
        list.add(new Example(2));

        Collections.sort(list);

        for (Example example : list) {
            System.out.println(example.getValue());
        }
    }
}
```

In this example, the `Example` class implements the `Comparable` interface and overrides the `compareTo()` method. The `compareTo()` method compares objects based on their `value` property. By calling `Collections.sort()` on the list, the objects are sorted in ascending order of their `value` property.

2. **Comparator:** The `Comparator` interface, unlike `Comparable`, provides a separate entity for comparing objects. It allows you to define multiple comparison rules for objects that do not implement the `Comparable` interface or when you want to use different comparison logic than the natural ordering. The `Comparator` interface defines a method called `compare()`, which takes two objects as arguments and returns a negative integer, zero, or a positive integer to indicate the ordering relationship between the objects.

Here's an example of using `Comparator`:

```java
import java.util.ArrayList;
import java.util.Collections;
import java.util.Comparator;

public class Example {
    private int value;

    public Example(int value) {
        this.value = value;
    }

    public int getValue() {
        return value;
    }

    public static void main(String[] args) {
        ArrayList<Example> list = new ArrayList<>();
        list.add(new Example(3));
        list.add(new Example(1));
        list.add(new Example(2));

        Comparator<Example> comparator = Comparator.comparingInt(Example::getValue);
        Collections.sort(list, comparator);

        for (Example example : list) {
            System.out.println(example.getValue());
        }
    }
}
```

In this example, a `Comparator` is created using the `comparingInt()` method, which specifies that the comparison should be based on the `value` property of the `Example` objects. By passing the `comparator` to the `Collections.sort()` method, the list is sorted in ascending order of the `value` property, regardless of whether the `Example` class implements `Comparable`.

To summarize, `Comparable` is used to define the natural ordering of objects within a class, while `Comparator` is used to define custom ordering or comparison logic for objects, allowing sorting based on different criteria without modifying the object's class.



-------------------------------------------------------------------

## Type of exceptions in Java?
In Java, exceptions are categorized into two main types:

1. **Checked Exceptions**: These are exceptions that are checked at compile-time. It means the compiler will check to ensure that the code handles these exceptions, either by catching them with a try-catch block or declaring them in the method signature using the `throws` keyword. Examples include `IOException`, `SQLException`, and `ClassNotFoundException`.

2. **Unchecked Exceptions (Runtime Exceptions)**: These are exceptions that are not checked at compile-time. They typically occur due to programming errors or unexpected conditions at runtime. It's not mandatory to handle or declare unchecked exceptions, although it's still recommended for better program stability. Examples include `NullPointerException`, `ArrayIndexOutOfBoundsException`, and `ArithmeticException`.

It's important to handle exceptions appropriately in your code to ensure robustness and graceful error handling.
-------------------------------------------------------------------



## What is category of exceptions in Java ?

In Java, exceptions are divided into three main categories:

1. Checked Exceptions: These are exceptions that are checked at compile-time. They are subclasses of the `Exception` class (excluding subclasses of `RuntimeException` and its subclasses). Checked exceptions represent anticipated and recoverable error conditions. Examples include `IOException`, `SQLException`, and `ClassNotFoundException`. When a method throws a checked exception, the caller must handle or declare that exception.

2. Unchecked Exceptions: Also known as runtime exceptions, these exceptions are not checked at compile-time. They are subclasses of the `RuntimeException` class or its subclasses. Unchecked exceptions typically represent programming errors or unexpected conditions. Examples include `NullPointerException`, `ArrayIndexOutOfBoundsException`, and `IllegalArgumentException`. Methods are not required to declare or handle unchecked exceptions explicitly.

3. Errors: Errors are serious problems that are typically beyond the control of the application and should not be caught or handled by normal program flow. Examples include `OutOfMemoryError`, `StackOverflowError`, and `VirtualMachineError`. Errors are subclasses of the `Error` class and are usually not recoverable.

It's important to note that checked exceptions are part of the Java programming language's design for handling anticipated exceptional conditions, while unchecked exceptions and errors are meant to handle unexpected or fatal conditions.


-------------------------------------------------------------------

## What are the Java 8 introduce?

-------------------------------------------------------------------

## What is functional Interfaces in Java?

-------------------------------------------------------------------

## What is the difference with Spring Framework and Spring Boot?

- Avoid incompatibility of dependencies
- Spring boot introduce default configuration
- Spring Boot avoid using XMLs

-------------------------------------------------------------------

## What is Aspect oriented Programming ?

-------------------------------------------------------------------

## Type of autowired in Spring Boot?

-------------------------------------------------------------------

## What is IOC container in Spring Boot?

The IOC container in Spring Boot is responsible for managing and controlling the lifecycle of application objects (beans) by applying the principle of dependency injection. It handles the creation, configuration, and wiring of beans, decoupling components and simplifying dependency management.

-------------------------------------------------------------------

## Spring Bean Factory What is the rule?

The key rule of a Spring Bean Factory is that it is responsible for defining and creating instances of beans based on their bean definitions. Each bean must have a unique identifier, a class or factory method for instantiation, and may have dependencies and additional properties set by the container. The Bean Factory implements the inversion of control pattern and provides beans when requested by the application code.

## Types of Spring Context

In the Spring Framework, there are different types of application contexts that provide different features and functionalities. Here are some commonly used types of Spring contexts:

1. **AnnotationConfigApplicationContext:** This context is used for Java-based configuration, where beans are defined and configured using annotations such as `@Configuration`, `@ComponentScan`, and `@Bean`.

2. **ClassPathXmlApplicationContext:** This context loads bean definitions from XML configuration files located on the classpath. It is one of the most commonly used contexts in Spring for XML-based configuration.

3. **FileSystemXmlApplicationContext:** This context loads bean definitions from XML configuration files located in the file system rather than the classpath.

4. **XmlWebApplicationContext:** This context is specifically designed for web applications. It loads bean definitions from XML configuration files and provides additional web-related features such as integration with servlets and support for web-specific scopes.

5. **AnnotationConfigWebApplicationContext:** This context is similar to `AnnotationConfigApplicationContext`, but it is specifically designed for web applications. It supports Java-based configuration with annotations and provides web-related features.

6. **GenericApplicationContext:** This context is a generic, full-featured application context that can be customized and configured programmatically. It allows for dynamic registration and modification of bean definitions at runtime.

These are just a few examples of Spring contexts available. Each context type is designed for specific use cases and provides different configuration mechanisms. Developers can choose the appropriate context type based on their application requirements and preferences.


Certainly! Here are examples of how to create and use some of the commonly used Spring contexts:

1. **AnnotationConfigApplicationContext:**

```java
import org.springframework.context.annotation.AnnotationConfigApplicationContext;

public class MyApp {
    public static void main(String[] args) {
        AnnotationConfigApplicationContext context = new AnnotationConfigApplicationContext();
        context.register(AppConfig.class);
        context.refresh();
        
        MyBean myBean = context.getBean(MyBean.class);
        myBean.doSomething();
        
        context.close();
    }
}
```

2. **ClassPathXmlApplicationContext:**

```java
import org.springframework.context.support.ClassPathXmlApplicationContext;

public class MyApp {
    public static void main(String[] args) {
        ClassPathXmlApplicationContext context = new ClassPathXmlApplicationContext("applicationContext.xml");
        
        MyBean myBean = context.getBean(MyBean.class);
        myBean.doSomething();
        
        context.close();
    }
}
```

3. **XmlWebApplicationContext:**

```java
import org.springframework.web.context.support.XmlWebApplicationContext;

public class MyServlet extends HttpServlet {
    private XmlWebApplicationContext context;
    
    public void init() {
        context = new XmlWebApplicationContext();
        context.setConfigLocation("/WEB-INF/applicationContext.xml");
        context.setServletContext(getServletContext());
        context.refresh();
        
        MyBean myBean = context.getBean(MyBean.class);
        myBean.doSomething();
    }
    
    public void destroy() {
        context.close();
    }
}
```

4. **GenericApplicationContext:**

```java
import org.springframework.context.support.GenericApplicationContext;

public class MyApp {
    public static void main(String[] args) {
        GenericApplicationContext context = new GenericApplicationContext();
        
        // Register bean definitions programmatically
        context.registerBean(MyBean.class, () -> new MyBean());
        context.refresh();
        
        MyBean myBean = context.getBean(MyBean.class);
        myBean.doSomething();
        
        context.close();
    }
}
```

These examples demonstrate how to create and use different Spring contexts based on your configuration needs, whether it's Java-based configuration, XML-based configuration, or web application contexts.