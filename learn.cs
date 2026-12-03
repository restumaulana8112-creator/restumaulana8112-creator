using System;
using System.Collections.Generic;

class Program
{
    static void Main()
    {
        // Variables and common types
        string name = "Alex";
        int age = 20;
        double height = 1.75;
        bool isLearning = true;

        Console.WriteLine($"Hi, {name}! You are {age} years old.");
        Console.WriteLine($"Height: {height} m. Learning C#: {isLearning}");

        // A condition
        if (age >= 18)
        {
            Console.WriteLine("You are an adult.");
        }
        else
        {
            Console.WriteLine("You are under 18.");
        }

        // A loop
        for (int count = 1; count <= 3; count++)
        {
            Console.WriteLine($"Loop number {count}");
        }

        // A list and foreach loop
        List<string> topics = new List<string> { "variables", "conditions", "loops" };
        foreach (string topic in topics)
        {
            Console.WriteLine($"Topic: {topic}");
        }

        // Calling a method and creating an object
        int total = Add(4, 6);
        Console.WriteLine($"4 + 6 = {total}");

        Student student = new Student("Sam", 17);
        Console.WriteLine($"{student.Name} is {student.Age} years old.");
    }

    // A method takes inputs (parameters) and can return a value.
    static int Add(int first, int second)
    {
        return first + second;
    }
}

// A class describes the data an object holds.
class Student
{
    public string Name { get; }
    public int Age { get; }

    public Student(string name, int age)
    {
        Name = name;
        Age = age;
    }
}