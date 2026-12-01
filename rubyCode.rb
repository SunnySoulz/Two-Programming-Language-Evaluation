#Median method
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


#Min method
def min(array)
     return array[0]
end

#Max method
def max(array)
     return array[array.length-1]
end

#Mean method
def mean(array)
    sum = 0
    for a in array
        sum += a
    end
    sum / array.len()
end

#Standard deviation method
def standard_deviation(array){
    mean_value = mean(array)
}
# Principal idea for standard deviation is
Mean = mean(array)

Sums_squared = array of equal length to given array

for i in 0...array.length{
    Sums_squared[i] = ((array[i] -    mean)* (array[i] - mean))
}

Variance mean(Sums_squared)

sqrt(variance)