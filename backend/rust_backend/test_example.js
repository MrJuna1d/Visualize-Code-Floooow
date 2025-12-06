// Simple data flow: Function A -> Function B


function doubleValue(num) {
    const doubled = num * 2;
    console.log("Doubling:", num, "->", doubled);
    return doubled;
}

// Main execution - data flows from doubleValue to addTen
const input = 5;
const doubled = doubleValue(input);

