
#old median method ruby
def median(array)
if array.length < 2
    return array[0]
elsif array.length == 2
     return (array[0]+ array[1])/2
else 
    final_index = array.length - 2
    median(array[1..final_index])
 end
end




#Updated median method ruby
def median(array)
       if array.length == 0
             return 0
       elsif array.length == 1
             return array[0]
       elsif array.length % 2 == 0
              return (array[array.length/2 - 1) + array[array.length/2])/2
       else
           return array[array.length/2]
        end
end


# Max and min Ruby
def min(array)
     return array[0]
end

def max(array)
     return array[array.length-1]
end



# principal idea for mean is
Sum: i128 = 0

for a in array{
    Sum += a as i128
}

Sum / array.length as double;


# Principal idea for standard deviation is
Mean = mean(array)

Sums_squared = array of equal length to given array

for i in 0...array.length{
    Sums_squared[i] = ((array[i] -    mean)* (array[i] - mean))
}

Variance mean(Sums_squared)

sqrt(variance)