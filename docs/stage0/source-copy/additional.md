| Feature      | Comparator                                | Comparable                               |
|--------------|-------------------------------------------|------------------------------------------|
| Implementation | External to the element being compared  | Implemented by the element itself       |
| Usage        | Can compare objects of different classes  | Compares objects of the same class      |
| Flexibility  | Allows multiple comparison strategies     | Allows only one comparison strategy     |
| Implementation method | Uses the `compare()` method               | Uses the `compareTo()` method           |
| Interface    | Requires implementing the `Comparator` interface | Requires implementing the `Comparable` interface |

Here's a brief example illustrating both Comparator and Comparable interfaces:

```java
import java.util.*;

// Example class implementing Comparable
class Student implements Comparable<Student> {
    private String name;
    private int id;

    public Student(String name, int id) {
        this.name = name;
        this.id = id;
    }

    public int getId() {
        return id;
    }

    @Override
    public int compareTo(Student other) {
        return Integer.compare(this.id, other.id);
    }

    @Override
    public String toString() {
        return "Student{" +
                "name='" + name + '\'' +
                ", id=" + id +
                '}';
    }
}

// Example class implementing Comparator
class StudentComparator implements Comparator<Student> {
    @Override
    public int compare(Student s1, Student s2) {
        return s1.getName().compareTo(s2.getName());
    }
}

public class Main {
    public static void main(String[] args) {
        // Example using Comparable
        List<Student> students = new ArrayList<>();
        students.add(new Student("John", 3));
        students.add(new Student("Alice", 1));
        students.add(new Student("Bob", 2));
        Collections.sort(students);
        System.out.println("Students sorted by ID: " + students);

        // Example using Comparator
        List<Student> studentsWithComparator = new ArrayList<>();
        studentsWithComparator.add(new Student("John", 3));
        studentsWithComparator.add(new Student("Alice", 1));
        studentsWithComparator.add(new Student("Bob", 2));
        Collections.sort(studentsWithComparator, new StudentComparator());
        System.out.println("Students sorted by Name: " + studentsWithComparator);
    }
}
```

In this example, the `Student` class implements the `Comparable` interface to provide a natural ordering based on the student's ID. Additionally, a `StudentComparator` class is created to sort students based on their names, demonstrating the use of the `Comparator` interface.